//! Writing a shape's GLB, with meshopt compression and 16-bit positions (OUT-3), and reading one back
//! for the shape checks (CHK-1, CHK-3). Reading covers what writing makes, nothing more.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use crate::ldraw::file::{Color, Point};
use crate::ldraw::resolve::Credits;
use crate::shapes::mesh::Mesh;

/// The glTF extensions every shape uses, which a reader must support.
pub const EXTENSIONS: [&str; 2] = ["EXT_meshopt_compression", "KHR_mesh_quantization"];

const BYTE: u32 = 5120;
const SHORT: u32 = 5122;
const UNSIGNED_SHORT: u32 = 5123;
const UNSIGNED_INT: u32 = 5125;
const ARRAY_BUFFER: u32 = 34962;
const ELEMENT_ARRAY_BUFFER: u32 = 34963;
const TRIANGLES: u32 = 4;
const LINES: u32 = 1;
/// meshopt's vertex codec version 0, the one `EXT_meshopt_compression` allows.
const VERTEX_CODEC: i32 = 0;

/// Writes the mesh as a GLB: one node whose translation and scale are the mesh's offset and step, so
/// a reader with both extensions gets positions in LDU; one primitive per color of triangles and per
/// color of edge lines, each with a material named `ldraw:<color>`; and `copyright` in the asset.
///
/// # Errors
///
/// Fails when meshopt cannot encode a buffer, or the file would pass 4 GiB.
pub fn write(mesh: &Mesh, copyright: &str) -> Result<Vec<u8>> {
    let order = Reordered::new(mesh)?;
    let count = mesh.positions.len();
    let wide = count > 65535;
    let index_size = if wide { 4 } else { 2 };
    let mut streams = vec![
        Stream {
            encoded: meshopt::encode_vertex_buffer_level(&order.positions, 2, Some(VERTEX_CODEC))?,
            stride: 8,
            count,
            mode: "ATTRIBUTES",
        },
        Stream {
            encoded: meshopt::encode_vertex_buffer_level(&order.normals, 2, Some(VERTEX_CODEC))?,
            stride: 4,
            count,
            mode: "ATTRIBUTES",
        },
        Stream {
            encoded: meshopt::encode_index_buffer(&order.triangles, count)?,
            stride: index_size,
            count: order.triangles.len(),
            mode: "TRIANGLES",
        },
    ];
    if !order.lines.is_empty() {
        streams.push(Stream {
            encoded: meshopt::encode_index_sequence(&order.lines, count)?,
            stride: index_size,
            count: order.lines.len(),
            mode: "INDICES",
        });
    }
    let (body, views, fallback) = lay_out(&streams);

    let low: Vec<i16> = (0..3)
        .map(|axis| mesh.positions.iter().map(|p| p[axis]).min().unwrap_or(0))
        .collect();
    let high: Vec<i16> = (0..3)
        .map(|axis| mesh.positions.iter().map(|p| p[axis]).max().unwrap_or(0))
        .collect();
    let index_type = if wide { UNSIGNED_INT } else { UNSIGNED_SHORT };
    let colors: Vec<Color> = order
        .face_runs
        .iter()
        .chain(&order.line_runs)
        .map(|run| run.0)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let material = |color: Color| colors.binary_search(&color).unwrap_or_default();
    let mut accessors = vec![
        json!({"bufferView": 0, "componentType": SHORT, "count": count, "type": "VEC3", "min": low, "max": high}),
        json!({"bufferView": 1, "componentType": BYTE, "normalized": true, "count": count, "type": "VEC3"}),
    ];
    let mut primitives = Vec::new();
    for (view, mode, runs) in [(2, TRIANGLES, &order.face_runs), (3, LINES, &order.line_runs)] {
        for &(color, start, length) in runs {
            let attributes = if mode == TRIANGLES {
                json!({"POSITION": 0, "NORMAL": 1})
            } else {
                json!({"POSITION": 0})
            };
            primitives.push(json!({"attributes": attributes, "indices": accessors.len(),
                                   "material": material(color), "mode": mode}));
            accessors.push(json!({"bufferView": view, "byteOffset": start * index_size,
                                  "componentType": index_type, "count": length, "type": "SCALAR"}));
        }
    }
    let step = mesh.step();
    let materials: Vec<Value> = colors
        .iter()
        .map(|color| json!({"name": format!("ldraw:{color}"), "doubleSided": true}))
        .collect();
    let document = json!({
        "asset": {"version": "2.0", "generator": "brick-part-data", "copyright": copyright},
        "extensionsUsed": EXTENSIONS,
        "extensionsRequired": EXTENSIONS,
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{
            "mesh": 0,
            "translation": mesh.offset.map(|at| grid_to_ldu(at, step)),
            "scale": [step, step, step],
        }],
        "meshes": [{"primitives": primitives}],
        "materials": materials,
        "accessors": accessors,
        "bufferViews": views,
        "buffers": [
            {"byteLength": body.len()},
            {"byteLength": fallback, "extensions": {"EXT_meshopt_compression": {"fallback": true}}},
        ],
    });
    container(serde_json::to_string(&document)?.into_bytes(), body)
}

/// A mesh's buffers in meshopt's order: each color's triangles ordered for the vertex cache, and the
/// vertices ordered as they are first used.
struct Reordered {
    positions: Vec<[i16; 4]>,
    normals: Vec<[i8; 4]>,
    triangles: Vec<u32>,
    lines: Vec<u32>,
    /// Each color's triangles: color, first index, index count.
    face_runs: Vec<(Color, usize, usize)>,
    /// Each color's edge lines: color, first index, index count.
    line_runs: Vec<(Color, usize, usize)>,
}

impl Reordered {
    fn new(mesh: &Mesh) -> Result<Self> {
        let count = mesh.positions.len();
        let mut triangles: Vec<u32> = Vec::new();
        let mut face_runs = Vec::new();
        for (color, faces) in &mesh.faces {
            let flat: Vec<u32> = faces.iter().flatten().copied().collect();
            face_runs.push((*color, triangles.len(), flat.len()));
            triangles.extend(meshopt::optimize_vertex_cache(&flat, count));
        }
        // Vertices in the order the triangles, then the edge lines, first use them, as meshopt's
        // fetch optimization orders them; any other vertex after those.
        let line_indices = mesh.lines.iter().flat_map(|(_, pairs)| pairs.iter().flatten());
        let mut remap = vec![u32::MAX; count];
        let mut next = 0u32;
        let unused = 0..u32::try_from(count).context("too many vertices")?;
        for index in triangles.iter().chain(line_indices).copied().chain(unused) {
            let slot = &mut remap[index_of(index)];
            if *slot == u32::MAX {
                *slot = next;
                next += 1;
            }
        }
        let moved = |index: &u32| remap[index_of(*index)];
        let triangles = triangles.iter().map(moved).collect();
        let mut lines: Vec<u32> = Vec::new();
        let mut line_runs = Vec::new();
        for (color, pairs) in &mesh.lines {
            line_runs.push((*color, lines.len(), 2 * pairs.len()));
            lines.extend(pairs.iter().flatten().map(moved));
        }
        let mut positions = vec![[0i16; 4]; count];
        let mut normals = vec![[0i8; 4]; count];
        for (old, &new) in remap.iter().enumerate() {
            let position = mesh.positions[old];
            let normal = mesh.normals[old];
            positions[index_of(new)] = [position[0], position[1], position[2], 0];
            normals[index_of(new)] = [normal[0], normal[1], normal[2], 0];
        }
        Ok(Self {
            positions,
            normals,
            triangles,
            lines,
            face_runs,
            line_runs,
        })
    }
}

/// The binary chunk holding every compressed stream, each view's JSON, and the fallback buffer's
/// length: the streams uncompressed, one after another, each starting on 4 bytes.
fn lay_out(streams: &[Stream]) -> (Vec<u8>, Vec<Value>, usize) {
    let mut body = Vec::new();
    let mut fallback = 0;
    let mut views = Vec::new();
    for (number, stream) in streams.iter().enumerate() {
        let length = stream.stride * stream.count;
        let mut view = json!({
            "buffer": 1,
            "byteOffset": fallback,
            "byteLength": length,
            "extensions": {"EXT_meshopt_compression": {
                "buffer": 0,
                "byteOffset": body.len(),
                "byteLength": stream.encoded.len(),
                "byteStride": stream.stride,
                "count": stream.count,
                "mode": stream.mode,
            }},
        });
        if number < 2 {
            view["byteStride"] = json!(stream.stride);
            view["target"] = json!(ARRAY_BUFFER);
        } else {
            view["target"] = json!(ELEMENT_ARRAY_BUFFER);
        }
        views.push(view);
        body.extend(&stream.encoded);
        pad(&mut body, 0);
        fallback += length.next_multiple_of(4);
    }
    (body, views, fallback)
}

/// The GLB's copyright: the source, then each license with the authors whose files carry it (LIC-2a).
#[must_use]
pub fn copyright(credits: &Credits) -> String {
    let mut text = String::from("From the LDraw Parts Library, https://library.ldraw.org.");
    for (license, authors) in credits {
        let names: Vec<&str> = authors.iter().map(String::as_str).collect();
        if names.is_empty() {
            let _ = write!(text, " {license}.");
        } else {
            let _ = write!(text, " {license}: {}.", names.join(", "));
        }
    }
    text
}

struct Stream {
    encoded: Vec<u8>,
    stride: usize,
    count: usize,
    mode: &'static str,
}

/// A shape read back from its GLB.
#[derive(Clone, Debug, PartialEq)]
pub struct Decoded {
    /// Each vertex's position in LDU, after the node's translation and scale.
    pub positions: Vec<Point>,
    /// The triangles of each primitive, with the color its material names.
    pub faces: Vec<(Color, Vec<[u32; 3]>)>,
    /// The edge lines of each primitive, with the color its material names.
    pub lines: Vec<(Color, Vec<[u32; 2]>)>,
    /// The node's scale: the step between stored positions, in LDU.
    pub step: f64,
    /// The asset's copyright.
    pub copyright: String,
}

/// Reads a GLB that `write` made.
///
/// # Errors
///
/// Fails when the bytes are not such a GLB: a bad header or chunk, a field missing or out of range, or
/// a buffer meshopt cannot decode.
pub fn read(bytes: &[u8]) -> Result<Decoded> {
    if bytes.get(..4) != Some(b"glTF") || word(bytes, 4)? != 2 {
        bail!("not a version 2 GLB");
    }
    let json_length = index_of(word(bytes, 12)?);
    if word(bytes, 16)? != 0x4E4F_534A {
        bail!("the GLB's first chunk is not JSON");
    }
    let json_end = 20 + json_length;
    let document: Value = serde_json::from_slice(bytes.get(20..json_end).context("the JSON chunk is cut short")?)?;
    let body_length = index_of(word(bytes, json_end)?);
    let body = bytes
        .get(json_end + 8..json_end + 8 + body_length)
        .context("the binary chunk is cut short")?;

    let mut data = vec![0u8; number(&document["buffers"][1], "byteLength")?];
    for view in array(&document, "bufferViews")? {
        let ext = &view["extensions"]["EXT_meshopt_compression"];
        let start = number(ext, "byteOffset")?;
        let source = body
            .get(start..start + number(ext, "byteLength")?)
            .context("a compressed view is past the binary chunk")?;
        let count = number(ext, "count")?;
        let stride = number(ext, "byteStride")?;
        let decoded: Vec<u8> = match (ext["mode"].as_str(), stride) {
            (Some("ATTRIBUTES"), 4) => meshopt::decode_vertex_buffer::<[u8; 4]>(source, count)?.concat(),
            (Some("ATTRIBUTES"), 8) => meshopt::decode_vertex_buffer::<[u8; 8]>(source, count)?.concat(),
            (Some("TRIANGLES"), 2) => le(&meshopt::decode_index_buffer::<u16>(source, count)?, u16::to_le_bytes),
            (Some("TRIANGLES"), 4) => le(&meshopt::decode_index_buffer::<u32>(source, count)?, u32::to_le_bytes),
            (Some("INDICES"), 2) => le(&meshopt::decode_index_sequence::<u16>(source, count)?, u16::to_le_bytes),
            (Some("INDICES"), 4) => le(&meshopt::decode_index_sequence::<u32>(source, count)?, u32::to_le_bytes),
            (mode, stride) => bail!("a compressed view of mode {mode:?} and stride {stride} is not supported"),
        };
        let at = number(view, "byteOffset")?;
        data.get_mut(at..at + decoded.len())
            .context("a view is past the fallback buffer")?
            .copy_from_slice(&decoded);
    }

    let node = &document["nodes"][0];
    let translation = vector(&node["translation"], 0.0)?;
    let scale = vector(&node["scale"], 1.0)?;
    let primitives = array(&document["meshes"][0], "primitives")?;
    let first = primitives.first().context("the mesh has no primitive")?;
    let raw = accessor(&document, &data, number(&first["attributes"], "POSITION")?, SHORT, 3)?;
    let positions = raw
        .as_chunks::<3>()
        .0
        .iter()
        .map(|stored| -> Result<Point> {
            let mut point = [0.0; 3];
            for (axis, value) in point.iter_mut().enumerate() {
                *value = translation[axis] + f64::from(i16::try_from(stored[axis])?) * scale[axis];
            }
            Ok(point)
        })
        .collect::<Result<_>>()?;

    let mut faces = Vec::new();
    let mut lines = Vec::new();
    for primitive in primitives {
        let indices = number(primitive, "indices")?;
        let kind = document["accessors"][indices]["componentType"]
            .as_u64()
            .unwrap_or_default();
        let wide = kind == u64::from(UNSIGNED_INT);
        let values = accessor(
            &document,
            &data,
            indices,
            if wide { UNSIGNED_INT } else { UNSIGNED_SHORT },
            1,
        )?;
        let values: Vec<u32> = values.iter().map(|&v| u32::try_from(v).unwrap_or(u32::MAX)).collect();
        let name = document["materials"][number(primitive, "material")?]["name"]
            .as_str()
            .unwrap_or_default();
        let color: Color = name
            .strip_prefix("ldraw:")
            .and_then(|code| code.parse().ok())
            .with_context(|| format!("the material `{name}` names no LDraw color"))?;
        match number(primitive, "mode")? {
            4 => faces.push((color, values.as_chunks::<3>().0.to_vec())),
            1 => lines.push((color, values.as_chunks::<2>().0.to_vec())),
            mode => bail!("a primitive of mode {mode} is not supported"),
        }
    }
    Ok(Decoded {
        positions,
        faces,
        lines,
        step: scale[0],
        copyright: document["asset"]["copyright"].as_str().unwrap_or_default().to_owned(),
    })
}

/// The values of an accessor of `components` numbers each, of the given component type, widened.
fn accessor(document: &Value, data: &[u8], index: usize, kind: u32, components: usize) -> Result<Vec<i64>> {
    let accessor = &document["accessors"][index];
    if accessor["componentType"].as_u64() != Some(u64::from(kind)) {
        bail!("accessor {index} is not of component type {kind}");
    }
    let view = &document["bufferViews"][number(accessor, "bufferView")?];
    let size = if kind == UNSIGNED_INT { 4 } else { 2 };
    let stride = view["byteStride"]
        .as_u64()
        .map_or(Ok(size * components), usize::try_from)?;
    let start = number(view, "byteOffset")? + accessor["byteOffset"].as_u64().map_or(Ok(0), usize::try_from)?;
    let mut values = Vec::new();
    for item in 0..number(accessor, "count")? {
        for component in 0..components {
            let at = start + item * stride + component * size;
            let bytes = data.get(at..at + size).context("an accessor is past its buffer")?;
            values.push(match kind {
                UNSIGNED_INT => i64::from(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
                UNSIGNED_SHORT => i64::from(u16::from_le_bytes([bytes[0], bytes[1]])),
                _ => i64::from(i16::from_le_bytes([bytes[0], bytes[1]])),
            });
        }
    }
    Ok(values)
}

fn container(mut text: Vec<u8>, mut body: Vec<u8>) -> Result<Vec<u8>> {
    pad(&mut text, b' ');
    pad(&mut body, 0);
    let total = 28 + text.len() + body.len();
    let size = |length: usize| u32::try_from(length).context("a GLB cannot pass 4 GiB");
    let mut out = Vec::with_capacity(total);
    out.extend(b"glTF");
    out.extend(2u32.to_le_bytes());
    out.extend(size(total)?.to_le_bytes());
    out.extend(size(text.len())?.to_le_bytes());
    out.extend(b"JSON");
    out.extend(text);
    out.extend(size(body.len())?.to_le_bytes());
    out.extend(b"BIN\0");
    out.extend(body);
    Ok(out)
}

fn pad(bytes: &mut Vec<u8>, fill: u8) {
    bytes.resize(bytes.len().next_multiple_of(4), fill);
}

fn le<T: Copy, const N: usize>(values: &[T], to_bytes: fn(T) -> [u8; N]) -> Vec<u8> {
    values.iter().flat_map(|&value| to_bytes(value)).collect()
}

fn word(bytes: &[u8], at: usize) -> Result<u32> {
    let slice = bytes.get(at..at + 4).context("the GLB is cut short")?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn number(value: &Value, key: &str) -> Result<usize> {
    let found = value[key]
        .as_u64()
        .with_context(|| format!("no whole number `{key}`"))?;
    Ok(usize::try_from(found)?)
}

fn array<'a>(value: &'a Value, key: &str) -> Result<&'a Vec<Value>> {
    value[key].as_array().with_context(|| format!("no array `{key}`"))
}

fn vector(value: &Value, default: f64) -> Result<[f64; 3]> {
    if value.is_null() {
        return Ok([default; 3]);
    }
    let mut out = [default; 3];
    for (axis, slot) in out.iter_mut().enumerate() {
        *slot = value[axis]
            .as_f64()
            .context("a node's vector has a value that is not a number")?;
    }
    Ok(out)
}

fn index_of(value: u32) -> usize {
    usize::try_from(value).expect("a u32 fits a usize on every platform this builds for")
}

#[expect(
    clippy::cast_precision_loss,
    reason = "an offset in whole steps, far below 2^52 for any part that fits 16 bits"
)]
fn grid_to_ldu(at: i64, step: f64) -> f64 {
    at as f64 * step
}
