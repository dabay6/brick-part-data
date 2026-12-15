//! The shape checks every part's GLB passes before it is written: the mesh is sound (CHK-3), and it
//! holds every triangle the part's LDraw files resolve to (CHK-1).

use std::collections::HashMap;

use anyhow::{Result, bail};

use crate::ldraw::file::{Color, Point};
use crate::ldraw::resolve::Resolved;
use crate::shapes::glb::Decoded;
use crate::shapes::mesh::{GridPoint, area_vector, first_corner, grid, rotate, steps_per_ldu};

/// Slack for rounding in the arithmetic, in LDU, on top of half a step (CHK-1).
pub const ROUNDING: f64 = 0.001;

/// What the shape checks counted on a shape that passed them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShapeCheck {
    /// The triangles the GLB holds.
    pub triangles: usize,
    /// The resolved triangles dropped by design for having no area at the GLB's step.
    pub zero_area: usize,
    /// The resolved triangles dropped by design as exact duplicates.
    pub duplicates: usize,
}

/// Checks a decoded GLB against the part it was made from. CHK-3: the mesh has a triangle, every
/// position is finite and every index names a vertex. CHK-1: every resolved triangle with an area at
/// the GLB's step is in the GLB, in its color and winding, each corner within half a step plus
/// `ROUNDING` of the resolved corner on every axis; the GLB holds no other triangle; only triangles of
/// zero area and exact duplicates are missing, and they are counted.
///
/// # Errors
///
/// Fails, saying which check and why, when either check fails.
pub fn check(resolved: &Resolved, decoded: &Decoded) -> Result<ShapeCheck> {
    let count = decoded.positions.len();
    if decoded.faces.iter().all(|(_, faces)| faces.is_empty()) {
        bail!("CHK-3: the mesh has no triangle");
    }
    if decoded.positions.iter().flatten().any(|value| !value.is_finite()) {
        bail!("CHK-3: the mesh has a position that is not finite");
    }
    let indices = decoded
        .faces
        .iter()
        .flat_map(|(_, faces)| faces.iter().flatten())
        .chain(decoded.lines.iter().flat_map(|(_, lines)| lines.iter().flatten()));
    if indices
        .copied()
        .any(|index| usize::try_from(index).map_or(true, |index| index >= count))
    {
        bail!("CHK-3: an index names no vertex");
    }
    let Some(shift) = (0..=40).find(|&shift| (decoded.step * steps_per_ldu(shift) - 1.0).abs() < 1e-12) else {
        bail!("CHK-1: the step {} LDU is not a step of the grid", decoded.step);
    };
    let scale = steps_per_ldu(shift);
    let tolerance = decoded.step / 2.0 + ROUNDING;

    let mut stored: HashMap<(Color, [GridPoint; 3]), ([Point; 3], bool)> = HashMap::new();
    let mut extra = 0;
    for (color, faces) in &decoded.faces {
        for face in faces {
            let points = face.map(|index| decoded.positions[usize::try_from(index).unwrap_or_default()]);
            let on_grid = points.each_ref().map(|point| grid(point, scale));
            let first = first_corner(&on_grid);
            if stored
                .insert((*color, rotate(&on_grid, first)), (rotate(&points, first), false))
                .is_some()
            {
                extra += 1;
            }
        }
    }
    let mut result = ShapeCheck {
        triangles: stored.len(),
        ..ShapeCheck::default()
    };
    let (mut missing, mut far) = (0, 0);
    for triangle in &resolved.triangles {
        let on_grid = triangle.corners.each_ref().map(|corner| grid(corner, scale));
        if area_vector(&on_grid) == [0; 3] {
            result.zero_area += 1;
            continue;
        }
        let first = first_corner(&on_grid);
        match stored.get_mut(&(triangle.color, rotate(&on_grid, first))) {
            None => missing += 1,
            Some((_, true)) => result.duplicates += 1,
            Some((points, matched)) => {
                *matched = true;
                let corners = rotate(&triangle.corners, first);
                let near = (0..3).all(|k| (0..3).all(|axis| (points[k][axis] - corners[k][axis]).abs() <= tolerance));
                if !near {
                    far += 1;
                }
            }
        }
    }
    extra += stored.values().filter(|(_, matched)| !matched).count();
    if missing + extra + far > 0 {
        bail!(
            "CHK-1: {missing} triangles missing from the GLB, {extra} in it that the part does not resolve to, \
             {far} with a corner out of tolerance"
        );
    }
    Ok(result)
}
