//! Comparing a build's outputs with their references: a decoded shape with its reference triangles
//! (CHK-2), and a part's connection points with its reference points (CHK-5).

use anyhow::{Context, Result, bail};

use crate::connections::convert::Written;
use crate::ldraw::resolve::{Resolved, Triangle};
use crate::references::files::{PointsReference, ShapeReference};
use crate::shapes::check::{ROUNDING, ShapeCheck, check};
use crate::shapes::glb::Decoded;

/// How far a converted point's position may be from its reference's, in LDU: half the 1/64 LDU the
/// files round positions to, plus `ROUNDING`.
pub const POSITION_TOLERANCE: f64 = 1.0 / 128.0 + ROUNDING;
/// How far an entry of a converted point's orientation may be from its reference's: the files round
/// orientations to six decimals.
pub const ORIENTATION_TOLERANCE: f64 = 0.000_001;
/// The values LDCad gives a point whose line leaves them out. A reference that holds one of them is
/// matched by a converted point that leaves it out.
pub const DEFAULTS: [(&str, &str); 4] = [
    ("caps", "one"),
    ("center", "false"),
    ("gender", "M"),
    ("slide", "false"),
];

/// Compares a decoded shape with its reference, as CHK-1 compares it with the part's resolved
/// triangles: every reference triangle with an area at the shape's step is in the shape, each corner
/// within half a step plus `ROUNDING`, and the shape holds no other.
///
/// # Errors
///
/// Fails, saying what differs, when they differ.
pub fn compare_shape(reference: &ShapeReference, decoded: &Decoded) -> Result<ShapeCheck> {
    let resolved = Resolved {
        triangles: reference
            .triangles
            .iter()
            .map(|(color, c)| Triangle {
                color: *color,
                corners: [[c[0], c[1], c[2]], [c[3], c[4], c[5]], [c[6], c[7], c[8]]],
            })
            .collect(),
        ..Resolved::default()
    };
    check(&resolved, decoded).context("compared with its reference (CHK-2)")
}

/// Compares a part's converted points with its reference: each reference point is matched by its
/// own converted point of the same kind, its position within `POSITION_TOLERANCE`, its orientation
/// within `ORIENTATION_TOLERANCE`, and every value the reference gives it the same, numbers compared
/// as numbers and words without regard to case. A converted point of a kind the reference does not
/// cover is passed over, and so is a value the reference does not give.
///
/// # Errors
///
/// Fails, saying how many points are missing and how many are extra, when they differ.
pub fn compare_points(reference: &PointsReference, converted: &[Written]) -> Result<()> {
    let covered = |point: &&Written| reference.types.as_ref().is_none_or(|types| types.contains(&point.kind));
    let mut left: Vec<&Written> = converted.iter().filter(covered).collect();
    let mut missing = 0;
    for point in &reference.points {
        match left.iter().position(|candidate| same(point, candidate)) {
            Some(found) => {
                left.swap_remove(found);
            }
            None => missing += 1,
        }
    }
    if missing + left.len() > 0 {
        bail!(
            "CHK-5: {missing} reference points have no converted point, {} converted points are not in the reference",
            left.len()
        );
    }
    Ok(())
}

fn same(reference: &Written, converted: &Written) -> bool {
    let near = |a: &[f64], b: &[f64], tolerance: f64| a.iter().zip(b).all(|(a, b)| (a - b).abs() <= tolerance);
    reference.kind == converted.kind
        && near(&reference.position, &converted.position, POSITION_TOLERANCE)
        && near(&reference.orientation, &converted.orientation, ORIENTATION_TOLERANCE)
        && reference.values.iter().all(|(name, value)| {
            converted
                .values
                .get(name)
                .map(String::as_str)
                .or_else(|| {
                    DEFAULTS
                        .iter()
                        .find(|(given, _)| given == name)
                        .map(|(_, value)| *value)
                })
                .is_some_and(|given| same_value(value, given))
        })
}

/// Whether two values say the same: the same words, numbers compared as numbers and words without
/// regard to case, however they are spaced.
fn same_value(a: &str, b: &str) -> bool {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.split_whitespace().collect(), b.split_whitespace().collect());
    a.len() == b.len()
        && a.iter()
            .zip(&b)
            .all(|(a, b)| match (a.parse::<f64>(), b.parse::<f64>()) {
                (Ok(a), Ok(b)) => (a - b).abs() <= f64::EPSILON * a.abs().max(1.0),
                _ => a.eq_ignore_ascii_case(b),
            })
}
