//! CHK-4: connection points lie on their parts: inside the bounding box grown by 1 LDU, and within
//! 8 LDU of the surface.

use brick_part_data::connections::check::{OffPart, off_part};
use brick_part_data::ldraw::resolve::Triangle;

/// A 40 by 40 LDU square at y = 0, as two triangles.
fn square() -> Vec<Triangle> {
    let corners = [
        [-20.0, 0.0, -20.0],
        [20.0, 0.0, -20.0],
        [20.0, 0.0, 20.0],
        [-20.0, 0.0, 20.0],
    ];
    vec![
        Triangle {
            color: 16,
            corners: [corners[0], corners[1], corners[2]],
        },
        Triangle {
            color: 16,
            corners: [corners[0], corners[2], corners[3]],
        },
    ]
}

#[test]
fn passes_points_on_the_surface_or_near_it() {
    let points = [[0.0, 0.0, 0.0], [20.0, 0.0, 20.0], [0.0, 1.0, 0.0], [20.5, 0.0, -20.5]];
    assert_eq!(off_part(&square(), &points), []);
}

#[test]
fn reports_points_outside_the_grown_box() {
    let points = [[0.0, 1.5, 0.0], [21.5, 0.0, 0.0], [0.0, -1.0, 0.0]];
    assert_eq!(
        off_part(&square(), &points),
        [0, 1].map(|point| OffPart {
            point,
            reason: "outside the part's bounding box grown by 1 LDU".to_owned()
        })
    );
}

#[test]
fn passes_a_point_8_ldu_from_the_surface_and_reports_one_further() {
    // The square and a wall along its back edge, 24 LDU high, so the box reaches y = 24.
    let mut triangles = square();
    triangles.push(Triangle {
        color: 16,
        corners: [[-20.0, 0.0, -20.0], [-20.0, 24.0, -20.0], [20.0, 24.0, -20.0]],
    });
    let points = [[0.0, 8.0, 0.0], [0.0, 9.0, 0.0], [0.0, 24.0, 20.0]];
    assert_eq!(
        off_part(&triangles, &points),
        [1, 2].map(|point| OffPart {
            point,
            reason: "more than 8 LDU from the part's surface".to_owned()
        })
    );
}

#[test]
fn checks_a_part_with_one_huge_triangle_quickly() {
    // A box of about 12,500 cubes a side: indexing every cube would never finish.
    let triangles = [Triangle {
        color: 16,
        corners: [
            [0.0, 0.0, 0.0],
            [100_000.0, 100_000.0, 100_000.0],
            [0.0, 100_000.0, 0.0],
        ],
    }];
    let points = [[0.0, 0.0, 0.0], [50_000.0, 50_000.0, 0.0]];
    assert_eq!(
        off_part(&triangles, &points),
        [OffPart {
            point: 1,
            reason: "more than 8 LDU from the part's surface".to_owned()
        }]
    );
}

#[test]
fn reports_every_point_of_a_part_with_no_triangles() {
    assert_eq!(
        off_part(&[], &[[0.0; 3]]),
        [OffPart {
            point: 0,
            reason: "the part has no triangles".to_owned()
        }]
    );
}
