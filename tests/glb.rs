//! OUT-3, CHK-1, CHK-3 and LIC-2a: writing a shape's GLB, reading it back, and checking it against the
//! part it was made from.

use std::collections::{BTreeMap, BTreeSet};

use brick_part_data::ldraw::resolve::{Edge, Resolved, Triangle};
use brick_part_data::shapes::check::check;
use brick_part_data::shapes::glb::{self, EXTENSIONS, copyright};
use brick_part_data::shapes::mesh::Mesh;
use serde_json::Value;

/// A wedge: two colors of triangles, one of them the main color, and edge lines.
fn wedge() -> Resolved {
    let (a, b, c, d) = ([0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [0.0, -24.0, 0.0], [0.0, 0.0, 20.0]);
    Resolved {
        triangles: vec![
            Triangle {
                color: 16,
                corners: [a, c, b],
            },
            Triangle {
                color: 16,
                corners: [a, b, d],
            },
            Triangle {
                color: 4,
                corners: [a, d, c],
            },
            Triangle {
                color: 4,
                corners: [b, c, d],
            },
        ],
        edges: vec![
            Edge {
                color: 24,
                ends: [a, b],
            },
            Edge { color: 0, ends: [c, d] },
        ],
        ..Resolved::default()
    }
}

fn document(bytes: &[u8]) -> Value {
    let length = usize::try_from(u32::from_le_bytes(bytes[12..16].try_into().unwrap())).unwrap();
    serde_json::from_slice(&bytes[20..20 + length]).unwrap()
}

#[test]
fn writes_a_glb_a_reader_gets_back_in_ldu() {
    let resolved = wedge();
    let mesh = Mesh::build(&resolved).unwrap();
    let bytes = glb::write(&mesh, "the credits").unwrap();
    assert_eq!(&bytes[..4], b"glTF");
    assert_eq!(bytes.len() % 4, 0);

    let decoded = glb::read(&bytes).unwrap();
    assert_eq!(decoded.copyright, "the credits");
    assert_eq!(decoded.step, 1.0 / 64.0);
    let colors: Vec<u32> = decoded.faces.iter().map(|(color, _)| *color).collect();
    assert_eq!(colors, [4, 16]);
    let line_colors: Vec<u32> = decoded.lines.iter().map(|(color, _)| *color).collect();
    assert_eq!(line_colors, [0, 24]);
    let corners = [[0.0, -24.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 20.0], [20.0, 0.0, 0.0]];
    assert!(corners.iter().all(|corner| decoded.positions.contains(corner)));
    assert!(decoded.positions.iter().all(|position| corners.contains(position)));
    let result = check(&resolved, &decoded).unwrap();
    assert_eq!((result.triangles, result.zero_area, result.duplicates), (4, 0, 0));
}

#[test]
fn requires_both_extensions_and_meshopt_codec_version_0() {
    let bytes = glb::write(&Mesh::build(&wedge()).unwrap(), "").unwrap();
    let json = document(&bytes);
    for key in ["extensionsUsed", "extensionsRequired"] {
        assert_eq!(json[key], serde_json::json!(EXTENSIONS));
    }
    let node = &json["nodes"][0];
    assert_eq!(node["scale"], serde_json::json!([1.0 / 64.0, 1.0 / 64.0, 1.0 / 64.0]));
    assert_eq!(node["translation"], serde_json::json!([10.0, -12.0, 10.0]));
    assert!(
        json["materials"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["name"].as_str().unwrap().starts_with("ldraw:"))
    );
    let body_start = 20 + usize::try_from(u32::from_le_bytes(bytes[12..16].try_into().unwrap())).unwrap() + 8;
    for view in json["bufferViews"].as_array().unwrap().iter().take(2) {
        let ext = &view["extensions"]["EXT_meshopt_compression"];
        assert_eq!(ext["mode"], "ATTRIBUTES");
        let start = body_start + usize::try_from(ext["byteOffset"].as_u64().unwrap()).unwrap();
        assert_eq!(meshopt::decode_vertex_version(&bytes[start..]), Some(0));
    }
}

#[test]
fn uses_32_bit_indices_past_65535_vertices() {
    let triangles = 22_000;
    let faces: Vec<[u32; 3]> = (0..triangles).map(|t| [3 * t, 3 * t + 1, 3 * t + 2]).collect();
    let positions: Vec<[i16; 3]> = (0..3 * triangles)
        .map(|v| {
            let v = i16::try_from(v % 30_000).unwrap();
            [v, v / 3 + i16::from(v % 3 == 1), i16::from(v % 3 == 2)]
        })
        .collect();
    let mesh = Mesh {
        shift: 0,
        offset: [0; 3],
        normals: vec![[0, 127, 0]; positions.len()],
        positions,
        faces: vec![(16, faces.clone())],
        lines: vec![],
        zero_area: 0,
        duplicates: 0,
    };
    let bytes = glb::write(&mesh, "").unwrap();
    assert_eq!(document(&bytes)["accessors"][2]["componentType"], 5125);
    let decoded = glb::read(&bytes).unwrap();
    assert_eq!(decoded.positions.len(), 66_000);
    assert_eq!(decoded.faces[0].1.len(), faces.len());
}

#[test]
fn counts_the_triangles_dropped_by_design() {
    let mut resolved = wedge();
    let first = resolved.triangles[0];
    resolved.triangles.push(Triangle {
        color: 16,
        corners: [first.corners[1], first.corners[2], first.corners[0]],
    });
    resolved.triangles.push(Triangle {
        color: 16,
        corners: [[0.0; 3], [0.001, 0.0, 0.0], [0.0, 1.0, 0.0]],
    });
    let mesh = Mesh::build(&resolved).unwrap();
    let decoded = glb::read(&glb::write(&mesh, "").unwrap()).unwrap();
    let result = check(&resolved, &decoded).unwrap();
    assert_eq!((result.triangles, result.zero_area, result.duplicates), (4, 1, 1));
}

#[test]
fn fails_a_glb_that_lost_moved_or_gained_a_triangle() {
    let resolved = wedge();
    let decoded = glb::read(&glb::write(&Mesh::build(&resolved).unwrap(), "").unwrap()).unwrap();

    let mut lost = decoded.clone();
    lost.faces[0].1.pop();
    let error = check(&resolved, &lost).unwrap_err().to_string();
    assert!(error.starts_with("CHK-1: 1 triangles missing"), "{error}");

    let mut moved = decoded.clone();
    for position in &mut moved.positions {
        position[0] += 0.25;
    }
    assert!(check(&resolved, &moved).unwrap_err().to_string().starts_with("CHK-1"));

    let mut recolored = decoded.clone();
    recolored.faces[0].0 = 2;
    assert!(
        check(&resolved, &recolored)
            .unwrap_err()
            .to_string()
            .starts_with("CHK-1")
    );

    let mut fewer = resolved.clone();
    fewer.triangles.truncate(3);
    assert!(
        check(&fewer, &decoded)
            .unwrap_err()
            .to_string()
            .contains("1 in it that the part does not")
    );
}

#[test]
fn fails_an_unsound_mesh() {
    let resolved = wedge();
    let decoded = glb::read(&glb::write(&Mesh::build(&resolved).unwrap(), "").unwrap()).unwrap();

    let mut out_of_range = decoded.clone();
    out_of_range.faces[0].1[0][0] = 99;
    assert_eq!(
        check(&resolved, &out_of_range).unwrap_err().to_string(),
        "CHK-3: an index names no vertex"
    );

    let mut not_finite = decoded.clone();
    not_finite.positions[0][1] = f64::NAN;
    assert!(
        check(&resolved, &not_finite)
            .unwrap_err()
            .to_string()
            .starts_with("CHK-3")
    );

    let mut empty = decoded;
    empty.faces.clear();
    assert_eq!(
        check(&resolved, &empty).unwrap_err().to_string(),
        "CHK-3: the mesh has no triangle"
    );
}

#[test]
fn refuses_bytes_that_are_not_a_glb() {
    assert!(glb::read(b"not a GLB at all").is_err());
    let bytes = glb::write(&Mesh::build(&wedge()).unwrap(), "").unwrap();
    assert!(glb::read(&bytes[..bytes.len() - 8]).is_err());
}

#[test]
fn credits_each_license_with_its_authors() {
    let mut credits = BTreeMap::new();
    credits.insert("CC BY 2.0".to_owned(), BTreeSet::from(["James Jessiman".to_owned()]));
    credits.insert(
        "CC BY 4.0".to_owned(),
        BTreeSet::from(["Bob".to_owned(), "Alice [alice]".to_owned()]),
    );
    credits.insert("no license stated".to_owned(), BTreeSet::new());
    assert_eq!(
        copyright(&credits),
        "From the LDraw Parts Library, https://library.ldraw.org. CC BY 2.0: James Jessiman. \
         CC BY 4.0: Alice [alice], Bob. no license stated."
    );
}
