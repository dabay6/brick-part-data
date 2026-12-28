//! OUT-5, OUT-5a and OUT-2a: filling a shape into a grid of 1 LDU cubes centered on whole LDU, the
//! grid's file, and its content checksum.

use std::collections::BTreeSet;

use brick_part_data::grids::fill::{CUBE_LIMIT, Fill, Grid, HEADER_BYTES, fill};
use brick_part_data::ldraw::file::Point;
use brick_part_data::ldraw::resolve::Triangle;
use brick_part_data::sources::pins::sha256_bytes;

/// The twelve triangles of a closed box from `low` to `high`, leaving out the faces `open` names:
/// 0 to 5 for the low x, high x, low y, high y, low z and high z sides.
fn cuboid(low: Point, high: Point, open: &[usize]) -> Vec<Triangle> {
    let corner = |x: bool, y: bool, z: bool| {
        [
            if x { high[0] } else { low[0] },
            if y { high[1] } else { low[1] },
            if z { high[2] } else { low[2] },
        ]
    };
    let mut triangles = Vec::new();
    for axis in 0..3 {
        for (side, at) in [false, true].into_iter().enumerate() {
            if open.contains(&(axis * 2 + side)) {
                continue;
            }
            let quad = [(false, false), (true, false), (true, true), (false, true)].map(|(a, b)| {
                let mut flags = [at; 3];
                flags[(axis + 1) % 3] = a;
                flags[(axis + 2) % 3] = b;
                corner(flags[0], flags[1], flags[2])
            });
            for corners in [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]] {
                triangles.push(Triangle { color: 16, corners });
            }
        }
    }
    triangles
}

fn grid(triangles: &[Triangle]) -> Grid {
    match fill(triangles).unwrap() {
        Fill::Solid(grid) => grid,
        other => panic!("expected a grid, got {other:?}"),
    }
}

fn shifted(triangles: &[Triangle], by: Point) -> Vec<Triangle> {
    triangles
        .iter()
        .map(|triangle| Triangle {
            color: triangle.color,
            corners: triangle
                .corners
                .map(|corner| [0, 1, 2].map(|axis| corner[axis] + by[axis])),
        })
        .collect()
}

fn shared(a: &Grid, b: &Grid) -> usize {
    let a: BTreeSet<[i32; 3]> = a.cubes().into_iter().collect();
    b.cubes().iter().filter(|cube| a.contains(*cube)).count()
}

/// A brick's body, 40 by 24 by 40 LDU, from y = 0 down to y = 24 as LDraw draws it.
fn body() -> Vec<Triangle> {
    cuboid([-20.0, 0.0, -20.0], [20.0, 24.0, 20.0], &[])
}

#[test]
fn fills_a_closed_box_and_takes_one_layer_off_every_side() {
    let grid = grid(&body());
    // The faces sit on whole LDU, in the middle of the cubes centered there, which the shrink takes
    // off: the solid is the box shrunk by half an LDU all round.
    assert_eq!(grid.origin, [-19, 1, -19]);
    assert_eq!(grid.size, [39, 23, 39]);
    assert_eq!(grid.count(), 39 * 23 * 39);
    assert!(grid.solid([0, 12, 0]) && grid.solid([-19, 1, 19]));
    assert!(!grid.solid([-20, 12, 0]) && !grid.solid([0, 24, 0]) && !grid.solid([0, 0, 0]));
    assert!(!grid.suspect());
}

#[test]
fn parts_that_touch_or_press_a_little_share_no_cube_and_parts_pushed_together_do() {
    let lower = grid(&body());
    let on_top = grid(&shifted(&body(), [0.0, -24.0, 0.0]));
    let side_by_side = grid(&shifted(&body(), [40.0, 0.0, 0.0]));
    let pressed = grid(&shifted(&body(), [0.0, -23.0, 0.0]));
    let a_plate_down = grid(&shifted(&body(), [0.0, -16.0, 0.0]));
    assert_eq!(shared(&lower, &on_top), 0);
    assert_eq!(shared(&lower, &side_by_side), 0);
    assert_eq!(
        shared(&lower, &pressed),
        0,
        "1 LDU of press is within the half-cube slack"
    );
    assert_eq!(shared(&lower, &a_plate_down), 39 * 7 * 39);
}

#[test]
fn a_gap_in_the_surface_lets_the_flood_in_and_leaves_no_solid_cube() {
    let open_top = cuboid([-20.0, 0.0, -20.0], [20.0, 24.0, 20.0], &[2]);
    assert_eq!(fill(&open_top).unwrap(), Fill::Empty);
}

#[test]
fn a_grid_filling_less_than_2_percent_of_its_box_is_suspect() {
    let mut two = cuboid([0.0; 3], [4.0; 3], &[]);
    two.extend(cuboid([500.0, 0.0, 0.0], [504.0, 4.0, 4.0], &[]));
    let grid = grid(&two);
    assert_eq!(grid.size, [503, 3, 3]);
    assert_eq!(grid.count(), 54);
    assert!(grid.suspect());
}

/// A grid `long` cubes long, and one cube high and deep, whose first cube alone is solid.
fn one_solid_cube_in(long: u32) -> Grid {
    let mut bytes = vec![0; 12];
    for size in [long, 1, 1] {
        bytes.extend(size.to_le_bytes());
    }
    bytes.push(1);
    bytes.resize(HEADER_BYTES + usize::try_from(long.div_ceil(8)).unwrap(), 0);
    Grid::from_bytes(&bytes).unwrap()
}

#[test]
fn a_grid_filling_exactly_2_percent_of_its_box_is_not_suspect() {
    assert!(!one_solid_cube_in(50).suspect());
    assert!(one_solid_cube_in(51).suspect());
}

#[test]
fn a_part_too_big_gets_no_grid_and_says_how_big() {
    let huge = [Triangle {
        color: 16,
        corners: [[0.0, 0.0, 0.0], [1000.0, 0.0, 0.0], [0.0, 1000.0, 1000.0]],
    }];
    let Fill::TooBig(cubes) = fill(&huge).unwrap() else {
        panic!("a box of 1001 cubes a side is over the limit");
    };
    assert_eq!(cubes, 1001 * 1001 * 1001);
    assert!(cubes > CUBE_LIMIT);
}

#[test]
fn refuses_a_thin_part_whose_box_with_its_empty_layers_is_too_big_to_flood() {
    // One cube thick on y and z, so under the limit, but 7 by 7 cubes round once padded.
    let strip = [Triangle {
        color: 16,
        corners: [[0.0, 0.0, 0.0], [90_000_000.0, 0.0, 0.0], [0.0, 0.0, 0.4]],
    }];
    assert_eq!(
        fill(&strip).unwrap_err().to_string(),
        "its box, with the empty layers round it, has 4410000343 cubes, more than the 4294967295 a fill can hold"
    );
}

#[test]
fn passes_over_triangles_of_zero_area_and_refuses_corners_that_are_not_numbers() {
    let mut with_a_line = body();
    with_a_line.push(Triangle {
        color: 16,
        corners: [[0.0, -50.0, 0.0], [10.0, -50.0, 0.0], [20.0, -50.0, 0.0]],
    });
    assert_eq!(grid(&with_a_line), grid(&body()));

    let mut bad = body();
    bad[0].corners[0][1] = f64::NAN;
    assert_eq!(
        fill(&bad).unwrap_err().to_string(),
        "a triangle has a corner that is not a finite number"
    );
    let line = &with_a_line[with_a_line.len() - 1..];
    assert_eq!(fill(line).unwrap_err().to_string(), "no triangle of the part has area");
}

#[test]
fn refuses_corners_too_far_from_the_origin_for_the_grid() {
    let far = "a triangle has a corner more than 1000000000 LDU from the origin";
    let wide = [Triangle {
        color: 16,
        corners: [[-1e19, 0.0, 0.0], [1e19, 0.0, 0.0], [0.0, 1.0, 0.0]],
    }];
    assert_eq!(fill(&wide).unwrap_err().to_string(), far);
    let away = shifted(&body(), [1e12, 0.0, 0.0]);
    assert_eq!(fill(&away).unwrap_err().to_string(), far);
    let edge = shifted(&body(), [999_999_000.0, 0.0, 0.0]);
    assert_eq!(grid(&edge).origin, [999_998_981, 1, -19]);
}

#[test]
fn writes_the_origin_and_size_then_one_bit_a_cube_and_reads_it_back() {
    let grid = grid(&body());
    let bytes = grid.to_bytes();
    let words: Vec<[u8; 4]> = bytes[..HEADER_BYTES]
        .chunks(4)
        .map(|word| word.try_into().unwrap())
        .collect();
    assert_eq!(
        words[..3]
            .iter()
            .map(|word| i32::from_le_bytes(*word))
            .collect::<Vec<_>>(),
        [-19, 1, -19]
    );
    assert_eq!(
        words[3..]
            .iter()
            .map(|word| u32::from_le_bytes(*word))
            .collect::<Vec<_>>(),
        [39, 23, 39]
    );
    assert_eq!(bytes.len(), HEADER_BYTES + (39 * 23 * 39_usize).div_ceil(8));
    assert_eq!(
        bytes[HEADER_BYTES], 0xff,
        "every cube of a full box is solid, from the lowest bit"
    );
    assert_eq!(Grid::from_bytes(&bytes).unwrap(), grid);
    assert_eq!(
        Grid::from_bytes(&bytes[..bytes.len() - 1]).unwrap_err().to_string(),
        "a grid of [39, 23, 39] cubes needs 4373 bytes of cubes, this one has 4372"
    );
    assert_eq!(
        Grid::from_bytes(&bytes[..10]).unwrap_err().to_string(),
        "a grid file needs 24 bytes of header, this one has 10"
    );
    // 39 * 23 * 39 cubes leave the top bit of the last byte as padding.
    let mut padded = bytes.clone();
    *padded.last_mut().unwrap() |= 0x80;
    assert_eq!(
        Grid::from_bytes(&padded).unwrap_err().to_string(),
        "a grid of [39, 23, 39] cubes has bits set past its last cube"
    );
}

#[test]
fn lists_the_cubes_by_z_then_y_then_x_and_checksums_their_centers() {
    let grid = grid(&cuboid([0.0; 3], [3.0, 4.0, 3.0], &[]));
    assert_eq!(
        grid.cubes(),
        [
            [1, 1, 1],
            [2, 1, 1],
            [1, 2, 1],
            [2, 2, 1],
            [1, 3, 1],
            [2, 3, 1],
            [1, 1, 2],
            [2, 1, 2],
            [1, 2, 2],
            [2, 2, 2],
            [1, 3, 2],
            [2, 3, 2]
        ]
    );
    let bytes: Vec<u8> = grid
        .cubes()
        .iter()
        .flatten()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    assert_eq!(grid.content_checksum(), sha256_bytes(&bytes));
}

#[test]
fn checksums_every_center_of_a_grid_hashed_in_several_pieces() {
    // The checksum hashes 4096 cubes at a time: exactly two pieces, then two and part of a third.
    for (high, count) in [([17.0, 33.0, 17.0], 8192), ([17.0, 34.0, 17.0], 8448)] {
        let grid = grid(&cuboid([0.0; 3], high, &[]));
        assert_eq!(grid.count(), count);
        let bytes: Vec<u8> = grid
            .cubes()
            .iter()
            .flatten()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        assert_eq!(grid.content_checksum(), sha256_bytes(&bytes));
    }
}

#[test]
fn the_checksum_does_not_change_with_the_order_of_the_triangles() {
    let mut reversed = body();
    reversed.reverse();
    assert_eq!(grid(&reversed).content_checksum(), grid(&body()).content_checksum());
    assert_ne!(
        grid(&shifted(&body(), [1.0, 0.0, 0.0])).content_checksum(),
        grid(&body()).content_checksum(),
        "the cubes' positions are in the part's coordinates"
    );
}
