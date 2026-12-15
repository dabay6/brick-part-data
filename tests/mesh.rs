//! OUT-3 and OUT-2a: the quantized mesh a shape's GLB holds, and its content checksum.

use brick_part_data::ldraw::file::Point;
use brick_part_data::ldraw::resolve::{Edge, Resolved, Triangle};
use brick_part_data::shapes::mesh::{Mesh, content_checksum};

fn triangle(color: u32, corners: [Point; 3]) -> Triangle {
    Triangle { color, corners }
}

fn part(triangles: Vec<Triangle>, edges: Vec<Edge>) -> Resolved {
    Resolved {
        triangles,
        edges,
        ..Resolved::default()
    }
}

/// Each corner of each triangle as the mesh stores it, back in LDU.
fn corners(mesh: &Mesh) -> Vec<(u32, [Point; 3])> {
    let step = mesh.step();
    let at = |index: u32| {
        let position = mesh.positions[usize::try_from(index).unwrap()];
        [0, 1, 2].map(|axis| (f64::from(i32::try_from(mesh.offset[axis]).unwrap()) + f64::from(position[axis])) * step)
    };
    mesh.faces
        .iter()
        .flat_map(|(color, faces)| faces.iter().map(move |face| (*color, face.map(at))))
        .collect()
}

#[test]
fn stores_positions_around_the_center_at_a_64th_of_an_ldu() {
    let resolved = part(
        vec![triangle(
            16,
            [[100.0, 0.0, 0.0], [120.0, 0.0, 0.0], [100.0, -24.0, 0.5]],
        )],
        vec![],
    );
    let mesh = Mesh::build(&resolved).unwrap();
    assert_eq!(mesh.shift, 0);
    assert_eq!(mesh.step(), 1.0 / 64.0);
    assert_eq!(mesh.offset, [110 * 64, -12 * 64, 16]);
    assert_eq!(
        corners(&mesh),
        [(16, [[100.0, -24.0, 0.5], [100.0, 0.0, 0.0], [120.0, 0.0, 0.0]])]
    );
}

#[test]
fn uses_a_coarser_step_for_a_part_too_big_for_16_bits() {
    let resolved = part(
        vec![triangle(16, [[0.0, 0.0, 0.0], [1100.0, 0.0, 0.0], [0.0, 1.0, 0.0]])],
        vec![],
    );
    let mesh = Mesh::build(&resolved).unwrap();
    assert_eq!(
        mesh.step(),
        1.0 / 32.0,
        "550 LDU either side of the center is past 32767 / 64"
    );
    assert!(mesh.positions.iter().all(|p| p[0].unsigned_abs() <= 32767));
}

#[test]
fn drops_triangles_of_no_area_and_exact_duplicates_and_counts_them() {
    let corners_a = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let resolved = part(
        vec![
            triangle(16, corners_a),
            triangle(16, [corners_a[1], corners_a[2], corners_a[0]]),
            triangle(4, corners_a),
            triangle(16, [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]]),
            triangle(16, [[0.0, 0.0, 0.0], [0.001, 0.0, 0.0], [0.0, 1.0, 0.0]]),
        ],
        vec![],
    );
    let mesh = Mesh::build(&resolved).unwrap();
    assert_eq!(mesh.zero_area, 2);
    assert_eq!(mesh.duplicates, 1);
    let colors: Vec<(u32, usize)> = mesh.faces.iter().map(|(color, faces)| (*color, faces.len())).collect();
    assert_eq!(
        colors,
        [(4, 1), (16, 1)],
        "grouped by color, the main color its own group"
    );
}

#[test]
fn refuses_a_part_with_nothing_to_draw() {
    assert!(Mesh::build(&part(vec![], vec![])).is_err());
    assert!(Mesh::build(&part(vec![triangle(16, [[0.0; 3], [1.0; 3], [2.0; 3]])], vec![])).is_err());
}

/// Two triangles sharing the edge from the origin to (0, 0, 10), the second turned by `degrees`
/// about it.
fn hinge(degrees: f64, edges: Vec<Edge>) -> Mesh {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let resolved = part(
        vec![
            triangle(16, [[0.0, 0.0, 0.0], [0.0, 0.0, 10.0], [-10.0, 0.0, 5.0]]),
            triangle(16, [[0.0, 0.0, 10.0], [0.0, 0.0, 0.0], [10.0 * cos, 10.0 * sin, 5.0]]),
        ],
        edges,
    );
    Mesh::build(&resolved).unwrap()
}

#[test]
fn shades_smoothly_across_a_shallow_fold_with_no_edge_line() {
    assert_eq!(
        hinge(10.0, vec![]).positions.len(),
        4,
        "the shared corners share one normal"
    );
    assert_eq!(
        hinge(60.0, vec![]).positions.len(),
        6,
        "a steep fold keeps a normal a face"
    );
    let line = Edge {
        color: 24,
        ends: [[0.0, 0.0, 0.0], [0.0, 0.0, 10.0]],
    };
    let hard = hinge(10.0, vec![line]);
    assert_eq!(hard.positions.len(), 6, "an edge line keeps the fold sharp");
    let [(color, lines)] = hard.lines.as_slice() else {
        panic!("one color of edge lines");
    };
    assert_eq!((*color, lines.len()), (24, 1));
    let ends = lines[0].map(|index| hard.positions[usize::try_from(index).unwrap()][2]);
    assert_eq!(
        ends.map(i16::unsigned_abs),
        [320, 320],
        "the line joins the hinge's ends, 5 LDU either side"
    );
}

#[test]
fn keeps_an_edge_line_whose_ends_no_triangle_has() {
    let resolved = part(
        vec![triangle(16, [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]])],
        vec![
            Edge {
                color: 24,
                ends: [[5.0, 5.0, 5.0], [0.0, 0.0, 0.0]],
            },
            Edge {
                color: 24,
                ends: [[0.0, 0.0, 0.0], [5.0, 5.0, 5.0]],
            },
            Edge {
                color: 0,
                ends: [[1.0, 1.0, 1.0], [1.0, 1.0, 1.0]],
            },
        ],
    );
    let mesh = Mesh::build(&resolved).unwrap();
    assert_eq!(mesh.positions.len(), 4);
    assert_eq!(mesh.normals[3], [0, -127, 0]);
    assert_eq!(
        mesh.lines,
        [(24, vec![[0, 3]])],
        "the duplicate and the line of no length are dropped"
    );
}

#[test]
fn checksums_content_not_order_or_rounding() {
    let a = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let b = [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0]];
    let line = Edge {
        color: 24,
        ends: [[0.0; 3], [1.0; 3]],
    };
    let turned = Edge {
        color: 24,
        ends: [[1.0; 3], [0.0; 3]],
    };
    let first = part(vec![triangle(16, a), triangle(4, b)], vec![line]);
    let reordered = part(
        vec![triangle(4, [b[2], b[0], b[1]]), triangle(16, a), triangle(16, a)],
        vec![turned, line],
    );
    let nudged = part(
        vec![triangle(16, [[0.001, 0.0, 0.0], a[1], a[2]]), triangle(4, b)],
        vec![line],
    );
    let recolored = part(vec![triangle(16, a), triangle(1, b)], vec![line]);
    let rewound = part(vec![triangle(16, [a[0], a[2], a[1]]), triangle(4, b)], vec![line]);
    let checksum = content_checksum(&first);
    assert_eq!(checksum.len(), 64);
    assert_eq!(content_checksum(&reordered), checksum);
    assert_eq!(content_checksum(&nudged), checksum);
    assert_ne!(content_checksum(&recolored), checksum);
    assert_ne!(content_checksum(&rewound), checksum);
}
