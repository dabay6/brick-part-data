//! The quantized mesh a shape's GLB holds (OUT-3), and the shape's content checksum (OUT-2a).

use std::fmt::Write as _;

use anyhow::{Result, bail};

use crate::ldraw::file::{Color, Point};
use crate::ldraw::resolve::Resolved;
use crate::sources::pins::sha256_bytes;

/// Faces that meet at less than this angle, in degrees, and share no edge line are shaded smoothly
/// across their shared edge. Above the 22.5 degrees between the faces of LDraw's 16-sided cylinders,
/// below the 45 degrees of a chamfer.
pub const SMOOTH_ANGLE_DEGREES: f64 = 35.0;

/// The most a stored position may be from the offset, in steps: a signed 16-bit number.
const REACH: i64 = 32767;

/// A point on a step's grid, in whole steps from the part's origin.
pub type GridPoint = [i64; 3];

/// A part's triangles and edge lines on one grid, in a canonical form: each triangle rotated so its
/// smallest corner comes first, keeping its winding, each edge line's smaller end first, each list
/// sorted, with triangles of zero area, edge lines of zero length and exact duplicates dropped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Canonical {
    /// The triangles kept, with their colors.
    pub triangles: Vec<(Color, [GridPoint; 3])>,
    /// The edge lines kept, with their colors.
    pub edges: Vec<(Color, [GridPoint; 2])>,
    /// How many triangles were dropped for having no area on the grid.
    pub zero_area: usize,
    /// How many triangles were dropped as exact duplicates of one kept.
    pub duplicates: usize,
}

impl Canonical {
    /// Quantizes `resolved` to the grid whose step is `2^shift / 64` LDU.
    #[must_use]
    pub fn new(resolved: &Resolved, shift: i32) -> Self {
        let scale = steps_per_ldu(shift);
        let mut zero_area = 0;
        let mut triangles = Vec::with_capacity(resolved.triangles.len());
        for triangle in &resolved.triangles {
            let corners = triangle.corners.each_ref().map(|corner| grid(corner, scale));
            if area_vector(&corners) == [0; 3] {
                zero_area += 1;
            } else {
                triangles.push((triangle.color, smallest_first(corners)));
            }
        }
        let before = triangles.len();
        triangles.sort_unstable();
        triangles.dedup();
        let duplicates = before - triangles.len();
        let mut edges: Vec<(Color, [GridPoint; 2])> = resolved
            .edges
            .iter()
            .filter_map(|edge| {
                let [a, b] = edge.ends.each_ref().map(|end| grid(end, scale));
                (a != b).then(|| (edge.color, if a < b { [a, b] } else { [b, a] }))
            })
            .collect();
        edges.sort_unstable();
        edges.dedup();
        Self {
            triangles,
            edges,
            zero_area,
            duplicates,
        }
    }
}

/// The content checksum of a shape (OUT-2a): the SHA-256 of its canonical form on the 1/64 LDU grid,
/// one line a triangle (`t`, the color, the corners) and one line an edge line (`e`, the color, the
/// ends), whatever step its GLB stores.
#[must_use]
pub fn content_checksum(resolved: &Resolved) -> String {
    let canonical = Canonical::new(resolved, 0);
    let mut text = String::new();
    for (color, corners) in &canonical.triangles {
        let _ = write!(text, "t {color}");
        for [x, y, z] in corners {
            let _ = write!(text, " {x} {y} {z}");
        }
        text.push('\n');
    }
    for (color, ends) in &canonical.edges {
        let _ = write!(text, "e {color}");
        for [x, y, z] in ends {
            let _ = write!(text, " {x} {y} {z}");
        }
        text.push('\n');
    }
    sha256_bytes(text.as_bytes())
}

/// A shape as its GLB stores it: 16-bit positions around an offset, 8-bit normals, and triangles and
/// edge lines grouped by color.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mesh {
    /// The step is `2^shift / 64` LDU: 0 for the finest, 1/64 LDU.
    pub shift: i32,
    /// The offset added to every position, in steps: the bounding box's center on the grid.
    pub offset: GridPoint,
    /// Each vertex's position, in steps from the offset.
    pub positions: Vec<[i16; 3]>,
    /// Each vertex's normal, as signed bytes, 127 for 1. A vertex only edge lines use points up.
    pub normals: Vec<[i8; 3]>,
    /// The triangles of each color, by color, as vertex indices.
    pub faces: Vec<(Color, Vec<[u32; 3]>)>,
    /// The edge lines of each color, by color, as vertex indices.
    pub lines: Vec<(Color, Vec<[u32; 2]>)>,
    /// How many triangles were dropped for having no area at this step.
    pub zero_area: usize,
    /// How many triangles were dropped as exact duplicates.
    pub duplicates: usize,
}

impl Mesh {
    /// The step between stored positions, in LDU.
    #[must_use]
    pub fn step(&self) -> f64 {
        1.0 / steps_per_ldu(self.shift)
    }

    /// Builds the mesh of a resolved part, at the finest step that fits 16 bits.
    ///
    /// # Errors
    ///
    /// Fails when the part has no triangle, none with an area, or a point that is not finite, or is
    /// too large for any step.
    ///
    /// # Panics
    ///
    /// Never on any input: it would mean a corner missing from the mesh's own list of corners, or a
    /// point outside 16 bits at the step chosen to hold every point.
    pub fn build(resolved: &Resolved) -> Result<Self> {
        if resolved.triangles.is_empty() {
            bail!("the part draws no triangles");
        }
        let (shift, offset) = fit(resolved)?;
        let canonical = Canonical::new(resolved, shift);
        if canonical.triangles.is_empty() {
            bail!("every triangle of the part has zero area");
        }
        let triangles = &canonical.triangles;

        let mut spots: Vec<GridPoint> = triangles.iter().flat_map(|(_, corners)| *corners).collect();
        spots.sort_unstable();
        spots.dedup();
        let spot = |point: &GridPoint| spots.binary_search(point).ok();
        let spot_of: Vec<usize> = triangles
            .iter()
            .flat_map(|(_, corners)| corners.map(|corner| spot(&corner).expect("every corner is a spot")))
            .collect();

        let normals = vertex_normals(triangles, &canonical.edges, &spot_of, &spot);
        let mut vertex_keys: Vec<(usize, [i8; 3])> = spot_of.iter().copied().zip(normals.iter().copied()).collect();
        let corner_keys = vertex_keys.clone();
        vertex_keys.sort_unstable();
        vertex_keys.dedup();
        let index = |key: &(usize, [i8; 3])| -> u32 {
            to_u32(vertex_keys.binary_search(key).expect("every corner's key is a vertex"))
        };

        let mut faces: Vec<(Color, Vec<[u32; 3]>)> = Vec::new();
        for (position, (color, _)) in triangles.iter().enumerate() {
            let corners = [0, 1, 2].map(|k| index(&corner_keys[3 * position + k]));
            match faces.last_mut() {
                Some((group_color, group)) if group_color == color => group.push(corners),
                _ => faces.push((*color, vec![corners])),
            }
        }

        let mut extra: Vec<GridPoint> = canonical
            .edges
            .iter()
            .flat_map(|(_, ends)| *ends)
            .filter(|end| spot(end).is_none())
            .collect();
        extra.sort_unstable();
        extra.dedup();
        let base = vertex_keys.len();
        let end_vertex = |end: &GridPoint| -> u32 {
            match spot(end) {
                Some(at) => to_u32(vertex_keys.partition_point(|key| key.0 < at)),
                None => to_u32(
                    base + extra
                        .binary_search(end)
                        .expect("every end off the triangles is an extra"),
                ),
            }
        };
        let mut lines: Vec<(Color, Vec<[u32; 2]>)> = Vec::new();
        for (color, ends) in &canonical.edges {
            let pair = ends.each_ref().map(end_vertex);
            match lines.last_mut() {
                Some((group_color, group)) if group_color == color => group.push(pair),
                _ => lines.push((*color, vec![pair])),
            }
        }

        let relative = |point: &GridPoint| -> [i16; 3] {
            [0, 1, 2].map(|axis| {
                i16::try_from(point[axis] - offset[axis]).expect("the step was chosen so every point fits 16 bits")
            })
        };
        let mut positions: Vec<[i16; 3]> = vertex_keys.iter().map(|(at, _)| relative(&spots[*at])).collect();
        let mut vertex_normals: Vec<[i8; 3]> = vertex_keys.iter().map(|(_, normal)| *normal).collect();
        positions.extend(extra.iter().map(relative));
        vertex_normals.extend(extra.iter().map(|_| [0, -127, 0]));

        Ok(Self {
            shift,
            offset,
            positions,
            normals: vertex_normals,
            faces,
            lines,
            zero_area: canonical.zero_area,
            duplicates: canonical.duplicates,
        })
    }
}

/// The finest step whose grid holds every point within 16 bits of the bounding box's center, and that
/// center on the grid.
fn fit(resolved: &Resolved) -> Result<(i32, GridPoint)> {
    let points = || {
        resolved
            .triangles
            .iter()
            .flat_map(|triangle| triangle.corners.iter())
            .chain(resolved.edges.iter().flat_map(|edge| edge.ends.iter()))
    };
    if points().flatten().any(|value| !value.is_finite()) {
        bail!("the part has a point that is not finite");
    }
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    for point in points() {
        for axis in 0..3 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
    }
    let center: Point = [0, 1, 2].map(|axis| f64::midpoint(low[axis], high[axis]));
    for shift in 0..=40 {
        let scale = steps_per_ldu(shift);
        let offset = grid(&center, scale);
        let fits = points().all(|point| {
            let at = grid(point, scale);
            (0..3).all(|axis| (at[axis] - offset[axis]).abs() <= REACH)
        });
        if fits {
            return Ok((shift, offset));
        }
    }
    bail!("the part is too large for 16-bit positions at any step")
}

/// Each corner's normal: the area-weighted mean of the faces it is shaded smoothly with. Two faces
/// are shaded smoothly across an edge they share when no edge line runs along it and they meet at
/// less than `SMOOTH_ANGLE_DEGREES`.
fn vertex_normals(
    triangles: &[(Color, [GridPoint; 3])],
    edges: &[(Color, [GridPoint; 2])],
    spot_of: &[usize],
    spot: &dyn Fn(&GridPoint) -> Option<usize>,
) -> Vec<[i8; 3]> {
    let areas: Vec<[f64; 3]> = triangles
        .iter()
        .map(|(_, corners)| area_vector(corners).map(to_f64))
        .collect();
    let units: Vec<[f64; 3]> = areas.iter().map(|area| unit(*area).unwrap_or([0.0; 3])).collect();

    let mut hard: Vec<(usize, usize)> = edges
        .iter()
        .filter_map(|(_, [a, b])| Some(ordered(spot(a)?, spot(b)?)))
        .collect();
    hard.sort_unstable();
    hard.dedup();

    // Each triangle edge: its two spots, lower first, and the corners at each.
    let mut sides: Vec<((usize, usize), usize, usize)> = Vec::with_capacity(spot_of.len());
    for face in 0..triangles.len() {
        for k in 0..3 {
            let (c, d) = (3 * face + k, 3 * face + (k + 1) % 3);
            let (low, high) = if spot_of[c] < spot_of[d] { (c, d) } else { (d, c) };
            sides.push(((spot_of[low], spot_of[high]), low, high));
        }
    }
    sides.sort_unstable();

    let limit = SMOOTH_ANGLE_DEGREES.to_radians().cos();
    let mut parent: Vec<usize> = (0..spot_of.len()).collect();
    let mut start = 0;
    while start < sides.len() {
        let key = sides[start].0;
        let end = start + sides[start..].iter().take_while(|side| side.0 == key).count();
        if hard.binary_search(&key).is_err() {
            for i in start..end {
                for j in i + 1..end {
                    let (_, low_i, high_i) = sides[i];
                    let (_, low_j, high_j) = sides[j];
                    if dot(units[low_i / 3], units[low_j / 3]) >= limit {
                        join(&mut parent, low_i, low_j);
                        join(&mut parent, high_i, high_j);
                    }
                }
            }
        }
        start = end;
    }

    let mut sums = vec![[0.0f64; 3]; spot_of.len()];
    for corner in 0..spot_of.len() {
        let root = find(&mut parent, corner);
        for axis in 0..3 {
            sums[root][axis] += areas[corner / 3][axis];
        }
    }
    (0..spot_of.len())
        .map(|corner| {
            let root = find(&mut parent, corner);
            let normal = unit(sums[root]).unwrap_or(units[corner / 3]);
            normal.map(to_byte)
        })
        .collect()
}

fn find(parent: &mut [usize], mut at: usize) -> usize {
    while parent[at] != at {
        parent[at] = parent[parent[at]];
        at = parent[at];
    }
    at
}

fn join(parent: &mut [usize], a: usize, b: usize) {
    let (a, b) = (find(parent, a), find(parent, b));
    parent[a.max(b)] = a.min(b);
}

fn ordered(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}

/// Grid steps per LDU for the step `2^shift / 64`.
pub(crate) fn steps_per_ldu(shift: i32) -> f64 {
    64.0 / 2f64.powi(shift)
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a rounded coordinate in whole steps; one past i64 saturates, and the step search refuses it"
)]
pub(crate) fn grid(point: &Point, scale: f64) -> GridPoint {
    point.map(|value| (value * scale).round() as i64)
}

/// Twice the triangle's area, as the vector its winding points along.
pub(crate) fn area_vector(corners: &[GridPoint; 3]) -> [i128; 3] {
    let [first, second, third] = corners.map(|corner| corner.map(i128::from));
    let along = [0, 1, 2].map(|axis| second[axis] - first[axis]);
    let across = [0, 1, 2].map(|axis| third[axis] - first[axis]);
    [
        along[1] * across[2] - along[2] * across[1],
        along[2] * across[0] - along[0] * across[2],
        along[0] * across[1] - along[1] * across[0],
    ]
}

/// The corners rotated so the smallest comes first, keeping the winding.
fn smallest_first(corners: [GridPoint; 3]) -> [GridPoint; 3] {
    rotate(&corners, first_corner(&corners))
}

/// Which corner is the smallest, the one a canonical triangle starts with.
pub(crate) fn first_corner(corners: &[GridPoint; 3]) -> usize {
    (0..3).min_by_key(|&k| corners[k]).unwrap_or(0)
}

/// The three values rotated to start at `first`, keeping their order around.
pub(crate) fn rotate<T: Copy>(values: &[T; 3], first: usize) -> [T; 3] {
    [0, 1, 2].map(|k| values[(first + k) % 3])
}

fn unit(vector: [f64; 3]) -> Option<[f64; 3]> {
    let length = dot(vector, vector).sqrt();
    (length > 1e-12).then(|| vector.map(|value| value / length))
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[expect(
    clippy::cast_precision_loss,
    reason = "an area on the grid, far below 2^52 for any part that fits 16 bits"
)]
fn to_f64(value: i128) -> f64 {
    value as f64
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a unit component times 127, rounded and clamped to the byte's range"
)]
fn to_byte(value: f64) -> i8 {
    (value * 127.0).round().clamp(-127.0, 127.0) as i8
}

fn to_u32(index: usize) -> u32 {
    u32::try_from(index).expect("a mesh has fewer than 2^32 vertices")
}
