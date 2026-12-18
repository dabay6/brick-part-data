//! CHK-6 and CHK-7: two placed parts' grids are compared only when they line up cube for cube, and
//! then share a cube or not.

use brick_part_data::grids::fill::Grid;
use brick_part_data::grids::overlap::{Aligned, Placement, align, shared};

const IDENTITY: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
/// A quarter turn about y: x goes to z.
const QUARTER: [f64; 9] = [0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0];

fn at(position: [f64; 3], rotation: [f64; 9]) -> Placement {
    Placement { position, rotation }
}

/// A grid whose first cube is centered on `origin`, `size` cubes, with the cubes at `solid` filled.
fn grid(origin: [i32; 3], size: [u32; 3], solid: &[[i32; 3]]) -> Grid {
    let count = usize::try_from(size.iter().product::<u32>()).unwrap();
    let mut bytes: Vec<u8> = origin.iter().flat_map(|value| value.to_le_bytes()).collect();
    bytes.extend(size.iter().flat_map(|value| value.to_le_bytes()));
    let mut bits = vec![0u8; count.div_ceil(8)];
    for cube in solid {
        let [x, y, z] = [0, 1, 2].map(|axis| usize::try_from(cube[axis] - origin[axis]).unwrap());
        let [sx, sy, _] = size.map(|value| usize::try_from(value).unwrap());
        let index = x + sx * (y + sy * z);
        bits[index / 8] |= 1 << (index % 8);
    }
    bytes.extend(bits);
    Grid::from_bytes(&bytes).unwrap()
}

/// A solid block of cubes from `low` to `high`, both included.
fn block(low: [i32; 3], high: [i32; 3]) -> Grid {
    let mut cubes = Vec::new();
    for x in low[0]..=high[0] {
        for y in low[1]..=high[1] {
            for z in low[2]..=high[2] {
                cubes.push([x, y, z]);
            }
        }
    }
    let size = [0, 1, 2].map(|axis| u32::try_from(high[axis] - low[axis] + 1).unwrap());
    grid(low, size, &cubes)
}

#[test]
fn whole_ldu_apart_in_the_same_axes_lines_up() {
    let aligned = align(&at([5.0, 0.0, 0.0], IDENTITY), &at([7.0, -24.0, 3.0], IDENTITY));
    assert_eq!(
        aligned,
        Some(Aligned {
            turn: [1, 0, 0, 0, 1, 0, 0, 0, 1],
            shift: [2, -24, 3]
        })
    );
}

#[test]
fn a_quarter_turn_is_undone_into_the_first_parts_axes() {
    let aligned = align(&at([0.0, 0.0, 0.0], QUARTER), &at([0.0, 0.0, 10.0], IDENTITY)).unwrap();
    assert_eq!(aligned.turn, [0, 0, 1, 0, 1, 0, -1, 0, 0]);
    assert_eq!(aligned.shift, [10, 0, 0]);
}

#[test]
fn rounding_within_the_tolerances_still_lines_up() {
    let nearly = [1.0005, 0.0, 0.0, 0.0, 0.9995, 0.0, 0.0, 0.0, 1.0];
    let aligned = align(&at([0.0; 3], IDENTITY), &at([2.005, 0.0, -0.009], nearly)).unwrap();
    assert_eq!(aligned.shift, [2, 0, 0]);
}

#[test]
fn an_odd_angle_or_a_part_ldu_does_not_line_up() {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let eighth = [s, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, s];
    assert_eq!(align(&at([0.0; 3], IDENTITY), &at([0.0; 3], eighth)), None);
    assert_eq!(align(&at([0.0; 3], IDENTITY), &at([0.5, 0.0, 0.0], IDENTITY)), None);
    assert_eq!(align(&at([0.0; 3], IDENTITY), &at([0.0, 0.02, 0.0], IDENTITY)), None);
}

#[test]
fn grids_that_only_touch_share_nothing_and_pushed_together_they_share_cubes() {
    let brick = block([-9, 1, -9], [9, 23, 9]);
    let on_top = align(&at([0.0; 3], IDENTITY), &at([0.0, -24.0, 0.0], IDENTITY)).unwrap();
    let plate_down = align(&at([0.0; 3], IDENTITY), &at([0.0, -16.0, 0.0], IDENTITY)).unwrap();
    assert_eq!(shared(&brick, &brick, &on_top), 0);
    assert_eq!(shared(&brick, &brick, &plate_down), 19 * 7 * 19);
}

#[test]
fn a_turned_part_is_compared_in_its_turned_place() {
    let rod = block([0, 0, 0], [9, 0, 0]);
    let cube = grid([0, 0, 5], [1, 1, 1], &[[0, 0, 5]]);
    let turned = align(&at([0.0; 3], IDENTITY), &at([0.0; 3], QUARTER)).unwrap();
    assert_eq!(shared(&cube, &rod, &turned), 1);
    assert_eq!(shared(&rod, &cube, &turned), 0);
}

#[test]
fn a_sheared_or_scaled_placement_does_not_line_up() {
    let sheared = [1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    assert_eq!(align(&at([0.0; 3], IDENTITY), &at([0.0; 3], sheared)), None);
    assert_eq!(align(&at([0.0; 3], sheared), &at([0.0; 3], sheared)), None);
    let doubled = [2.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0];
    let halved = [0.5, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.5];
    assert_eq!(align(&at([0.0; 3], doubled), &at([0.0; 3], halved)), None);
    let flat = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    assert_eq!(align(&at([0.0; 3], IDENTITY), &at([0.0; 3], flat)), None);
}

#[test]
fn a_placement_that_is_not_a_number_does_not_line_up() {
    let mut nan = IDENTITY;
    nan[1] = f64::NAN;
    assert_eq!(align(&at([0.0; 3], IDENTITY), &at([0.0; 3], nan)), None);
    assert_eq!(
        align(&at([0.0; 3], IDENTITY), &at([f64::NAN, 0.0, 0.0], IDENTITY)),
        None
    );
}
