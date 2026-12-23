//! Fit points: the `gen` points by which a tire joins its wheel and window glass its frame. Which points
//! are ones, why a build refuses one placed by hand (HAN-1), and which of an assembly's are filled already
//! (FUL-1).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::connections::by_hand::{JointKind, Points, Settled, Without};
use crate::connections::convert::{LIST_FILE, Written, unique};
use crate::connections::inherit::{Connection, Inheritance, determinant, dot, lengths};
use crate::connections::meta::Matrix;
use crate::ldraw::file::Point;
use crate::ldraw::library::{Library, part_name};

/// How far apart, in LDU, the points of two halves put together may be (FUL-1).
pub const TOGETHER: f64 = 3.0;
/// How far, in LDU, a point may be from an axle line and still be on it (FUL-1, TIR-2).
pub const ON_AXLE: f64 = 1.0;
/// How far apart along one axle line, in LDU, two rim points of one gender still make one seat (FUL-1).
pub const SEAT: f64 = 15.0;
/// How far two directions may be turned from each other, in degrees, and count as the same (CHE-1).
pub const TURNED: f64 = 1.0;
/// How far a direction of a point placed by hand may be from one unit long, and two of them from square, as
/// the cosine of the angle between them (HAN-1).
const OUT_OF_SHAPE: f64 = 0.001;

/// What a build knows of fit points, as the connections list keeps it for the steps after it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fits {
    /// The Shadow Library's groups whose points are fit points (HAN-6).
    pub library_groups: BTreeSet<String>,
    /// The tires and glass looked at and left without a point, with why (HAN-4).
    pub without: Vec<Without>,
    /// Each converted part's own fit points, placed by hand or given by the Shadow Library's file for it or
    /// for a subpart of it, by part. A part that only holds such a part is not here.
    pub points: BTreeMap<String, Vec<Written>>,
}

/// What the connections list of the build in `build` holds of fit points.
///
/// # Errors
///
/// Fails when the list cannot be read or holds nothing of them.
pub fn read(build: &Path) -> Result<Fits> {
    #[derive(Deserialize)]
    struct List {
        fits: Fits,
    }
    let path = build.join(LIST_FILE);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let list: List = serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))?;
    Ok(list.fits)
}

/// Which half of a fit `point` is, when it is a fit point: one placed by hand, or one of the Shadow
/// Library's whose group is among `library_groups`.
#[must_use]
pub fn kind(point: &Written, library_groups: &BTreeSet<String>) -> Option<JointKind> {
    let listed = || {
        let group = point.values.get("group");
        group.is_some_and(|group| library_groups.contains(group))
    };
    JointKind::of(&point.kind, &point.values).filter(|kind| kind.is_fit() && (point.added || listed()))
}

/// The group of a fit point: empty for a point that gives none, which no fit point does.
#[must_use]
pub fn group(point: &Written) -> &str {
    point.values.get("group").map_or("", String::as_str)
}

/// Why a build refuses a fit point placed by hand, when it does (HAN-1).
#[must_use]
pub fn refused(point: &Written) -> Option<&'static str> {
    let value = |name: &str| point.values.get(name).map_or("", String::as_str);
    if value("group").is_empty() {
        return Some("it has no `group`");
    }
    if !matches!(value("gender"), "M" | "F") {
        return Some("its `gender` is not `M` or `F`");
    }
    let mut words = value("bounding").split_whitespace();
    let sizes = match words.next() {
        Some("cyl") => 2,
        Some("box") => 3,
        _ => 0,
    };
    let given: Vec<Option<f64>> = words.map(|word| word.parse().ok()).collect();
    if sizes == 0 || given.len() != sizes || !given.iter().all(|size| size.is_some_and(|size| size > 0.0)) {
        return Some("its `bounding` is not `cyl` with a radius and half a length, or `box` with three half sizes");
    }
    if value("mirror") != "cor" {
        return Some("its `mirror` is not `cor`, so a mirrored part would lose it");
    }
    if value("match") != "group" {
        return Some("its `match` is not `group`");
    }
    let turn = &point.orientation;
    let square = |a: usize, b: usize| dot(&column(turn, a), &column(turn, b)).abs() <= OUT_OF_SHAPE;
    if lengths(turn).iter().any(|length| (length - 1.0).abs() > OUT_OF_SHAPE)
        || !(square(0, 1) && square(1, 2) && square(0, 2))
        || determinant(turn) < 0.0
    {
        return Some("its directions are not one unit long, square to each other and right-handed");
    }
    None
}

/// Marks as `filled` each fit point of `points`, one part's, whose partner is in the part too and put
/// together with it, and every other rim point of its seat (FUL-1). Returns how many it marked.
pub fn fill(points: &mut [Written], library_groups: &BTreeSet<String>) -> usize {
    let found: Vec<(usize, JointKind, Written)> = points
        .iter()
        .enumerate()
        .filter_map(|(at, point)| Some((at, kind(point, library_groups)?, point.clone())))
        .collect();
    let joined: Vec<&(usize, JointKind, Written)> = found
        .iter()
        .filter(|(_, kind, point)| {
            found
                .iter()
                .any(|(_, other, partner)| kind.partner() == Some(*other) && together(*kind, point, partner))
        })
        .collect();
    let mut filled = 0;
    for (at, kind, point) in &found {
        let same_seat = |(_, other, taken): &&(usize, JointKind, Written)| {
            other == kind && (taken == point || (kind.is_rim() && one_seat(point, taken)))
        };
        if joined.iter().any(same_seat) {
            points[*at].filled = true;
            filled += 1;
        }
    }
    filled
}

/// Whether `point`, a half of the kind `kind`, and its partner are put together (FUL-1).
fn together(kind: JointKind, point: &Written, partner: &Written) -> bool {
    group(point) == group(partner)
        && length(&apart(&point.position, &partner.position)) <= TOGETHER
        && (!kind.is_rim() || line_turned(&point.orientation, &partner.orientation) <= TURNED)
}

/// Whether two rim points of one gender are one place for one tire (FUL-1).
#[must_use]
pub fn one_seat(first: &Written, second: &Written) -> bool {
    let (along, off) = from_axle(&second.position, &first.position, &first.orientation);
    off <= ON_AXLE && along.abs() <= SEAT && line_turned(&first.orientation, &second.orientation) <= TURNED
}

/// How far `position` is from `origin` along the axle, the y direction of `orientation`, and how far it is
/// from that line.
#[must_use]
pub fn from_axle(position: &Point, origin: &Point, orientation: &Matrix) -> (f64, f64) {
    let way = column(orientation, 1);
    let way = way.map(|value| value / length(&way));
    let gap = apart(position, origin);
    let along = dot(&gap, &way);
    (along, length(&[0, 1, 2].map(|axis| gap[axis] - along * way[axis])))
}

/// How far the y directions of two orientations are turned from one line, in degrees, either way round.
#[must_use]
pub fn line_turned(first: &Matrix, second: &Matrix) -> f64 {
    let turned = turned(first, second, 1);
    turned.min(180.0 - turned)
}

/// How far column `at` of two orientations is turned from one to the other, in degrees.
#[must_use]
pub fn turned(first: &Matrix, second: &Matrix, at: usize) -> f64 {
    let (a, b) = (column(first, at), column(second, at));
    (dot(&a, &b) / (length(&a) * length(&b)))
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees()
}

/// Column `at` of a matrix: where it takes that axis.
fn column(matrix: &Matrix, at: usize) -> Point {
    [matrix[at], matrix[3 + at], matrix[6 + at]]
}

/// What moves `second` to `first`.
pub(crate) fn apart(first: &Point, second: &Point) -> Point {
    [0, 1, 2].map(|axis| first[axis] - second[axis])
}

/// A vector's length.
pub(crate) fn length(vector: &Point) -> f64 {
    dot(vector, vector).sqrt()
}

/// What a build of the files under the keys `converted` knows of fit points: the lists of `points`, and
/// each part's own points, those `settled` adds and those the Shadow Library gives it or its subparts. A part
/// whose own points do not gather is passed over: its entry in the connections list says why.
#[must_use]
pub fn gather(
    points: &Points,
    settled: &Settled,
    library: &Library,
    shadow: &Library,
    converted: &BTreeSet<String>,
) -> Fits {
    let inheritance = Inheritance::new(library, shadow).own_only();
    let mut own: BTreeMap<String, Vec<Written>> = BTreeMap::new();
    for key in converted {
        let given = inheritance.points(key).unwrap_or_default();
        let added = settled.points.get(key).into_iter().flatten();
        // A subpart placed twice, once mirrored, gives a point in its middle twice.
        let given: Vec<Connection> = given.iter().chain(added).cloned().collect();
        let fits: Vec<Written> = unique(&given)
            .into_iter()
            .filter(|point| kind(point, &points.library_groups).is_some())
            .collect();
        if !fits.is_empty() {
            own.insert(part_name(key).to_owned(), fits);
        }
    }
    let without = points.without.iter().filter(|part| part.kind.is_fit());
    Fits {
        library_groups: points.library_groups.clone(),
        without: without.cloned().collect(),
        points: own,
    }
}
