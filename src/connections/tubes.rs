//! Tube points: this project's own type of connection point, one at the mouth of every open tube a part
//! draws with a tube file (TUB-1 to TUB-3), and the rule by which one passes a reference (GTH-3). The
//! Shadow Library leaves tubes out on purpose, so these points are worked out from the LDraw files alone.

use crate::connections::convert::Written;
use crate::connections::inherit::{determinant, dot, lengths};
use crate::connections::meta::Matrix;
use crate::ldraw::file::Point;
use crate::ldraw::library::{Library, part_name};

/// The type of a tube point (TUB-1).
pub const KIND: &str = "tube";
/// The tube files, each a file directly in the library's `p/` folder, by name without `.dat` (TUB-3).
pub const FILES: [&str; 14] = [
    "stud4", "stud4a", "stud4h", "stud4f1n", "stud4f1s", "stud4f1w", "stud4f2n", "stud4f2s", "stud4f2w", "stud4f3n",
    "stud4f3s", "stud4f4n", "stud4f4s", "stud4f5n",
];
/// A tube file's mouth, in the file's own coordinates: the middle of the open end of its bore (TUB-3).
pub const MOUTH: Point = [0.0, -4.0, 0.0];
/// The orientation of a tube file's own point. Its y direction is the file's -y, so that minus Y points
/// from the mouth into the tube, and its x direction is turned with it, so that the three are right-handed
/// (GTH-1).
pub const INTO: Matrix = [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0];
/// How far a tube point's x or z direction may be from one unit long, and how far two of its directions
/// may be out of square, as the cosine of the angle between them (GTH-3).
const OUT_OF_SHAPE: f64 = 0.01;
/// The shortest a tube point's y direction may be: a reader makes it one unit long (GTH-3).
const SHORTEST: f64 = 0.01;
/// How near another, in LDU, a tube point of the same part repeats it (GTH-6).
const REPEATS_WITHIN: f64 = 0.5;
/// How near the same way, in degrees, the two then face (GTH-6).
const SAME_WAY_WITHIN: f64 = 8.0;

/// Whether the file under `key` is a tube file of `library`: one of [`FILES`], in its `p/` folder.
#[must_use]
pub fn is_tube_file(library: &Library, key: &str) -> bool {
    library.is_primitive(key) && FILES.contains(&part_name(key))
}

/// Why a reader could not use a tube point with this orientation, when it could not: its y direction has
/// no length to speak of, the tube is no longer round or a stud wide, or its directions are no longer
/// square to each other (GTH-3).
#[must_use]
pub fn fault(orientation: &Matrix) -> Option<&'static str> {
    let [x, y, z] = lengths(orientation);
    if y < SHORTEST {
        return Some("its y direction is shorter than 0.01");
    }
    if (x - 1.0).abs() > OUT_OF_SHAPE || (z - 1.0).abs() > OUT_OF_SHAPE {
        return Some("its x or z direction is more than 1 in 100 from one unit long");
    }
    let column = |at: usize| [orientation[at], orientation[3 + at], orientation[6 + at]];
    let cosine = |a: usize, b: usize, product: f64| (dot(&column(a), &column(b)) / product).abs();
    if cosine(0, 1, x * y) > OUT_OF_SHAPE || cosine(1, 2, y * z) > OUT_OF_SHAPE || cosine(0, 2, x * z) > OUT_OF_SHAPE {
        return Some("its directions are out of square by more than 1 in 100");
    }
    None
}

/// Why a build refuses a tube point placed by hand, when it does: it has values, a reader could not use
/// it, or its three directions are left-handed (HND-1).
#[must_use]
pub fn refused(point: &Written) -> Option<&'static str> {
    if !point.values.is_empty() {
        return Some("its values are not empty");
    }
    fault(&point.orientation)
        .or_else(|| (determinant(&point.orientation) < 0.0).then_some("its three directions are left-handed"))
}

/// Whether two tube points of one part are the same tube: within `REPEATS_WITHIN` of each other, and
/// facing within `SAME_WAY_WITHIN` of the same way. How either is turned about its own line says nothing
/// of a round tube (GTH-6).
#[must_use]
pub fn repeats(first: &Written, second: &Written) -> bool {
    let apart = [0, 1, 2].map(|axis| first.position[axis] - second.position[axis]);
    let way = |point: &Written| [point.orientation[1], point.orientation[4], point.orientation[7]];
    let (a, b) = (way(first), way(second));
    let cosine = dot(&a, &b) / (dot(&a, &a) * dot(&b, &b)).sqrt();
    dot(&apart, &apart).sqrt() <= REPEATS_WITHIN && cosine >= SAME_WAY_WITHIN.to_radians().cos()
}
