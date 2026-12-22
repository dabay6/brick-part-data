//! CHK-13: whether each print sits on the plain part it stands in as. The print code is cut from the
//! name alone (PTP-2), so each print's bounding box is compared with its plain part's, where the
//! print's end places it: a print that reaches beyond its plain part, or lies apart from it, may have
//! the wrong one. It is reported, with the print's own shape for the review page, and does not fail
//! the build. Each print the list in `tables::names` turns is compared with its plain part more closely,
//! by their corners, and fails the build when it is no longer turned (TRN-4 to TRN-7).

use std::array;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::checks::overlap::percent;
use crate::connections::meta::{Matrix, turn};
use crate::ldraw::file::Point;
use crate::ldraw::library::Library;
use crate::ldraw::resolve::Resolver;
use crate::shapes::convert;
use crate::tables::names::{self, End, NAMES_FILE, Placed, Selected};
use crate::tables::renames::{self, RENAMES_FILE};

/// What the check found, inside the build's folder.
pub const REPORT_FILE: &str = "prints.json";
/// The folder, inside the build's folder, that holds the listed prints' own shapes, for the review page
/// only: they are not in the archive.
pub const PRINTS_FOLDER: &str = "prints";
/// How far, in LDU, a print may reach beyond its plain part's box on any side without being listed.
pub const BEYOND_LIMIT: f64 = 4.0;
/// How far apart, in LDU, a corner of a plain part and a corner of its print may lie and still match (TRN-4).
const MATCH: f64 = 0.5;
/// The share of a plain part's corners, in percent, that match when the listed turn is right (TRN-4).
const FITS: f64 = 95.0;
/// How many percentage points more match without the turn when the print is no longer turned (TRN-4).
const CLEARLY: f64 = 20.0;

/// What the check found.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// How many prints stand in as a plain part, and were compared with it.
    pub compared: usize,
    /// The prints that do not sit on their plain part, by name.
    pub outliers: Vec<Outlier>,
    /// The prints that could not be compared, since their own files do not resolve, with why.
    pub unresolved: BTreeMap<String, String>,
    /// The listed turns that are wrong or in doubt, by the print's name; a right one is not among them
    /// (TRN-7).
    pub turns: Vec<Doubt>,
    /// The listed prints whose turn was not used, and so not checked, with why (TRN-6).
    pub unused_turns: BTreeMap<String, String>,
}

impl Report {
    /// Whether the check fails: a listed print is no longer turned from its plain part (TRN-4).
    #[must_use]
    pub fn fails(&self) -> bool {
        self.turns.iter().any(|turn| turn.wrong)
    }
}

/// A listed print whose turn is wrong or in doubt.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Doubt {
    /// The print's name.
    pub print: String,
    /// The plain part it stands in as.
    pub plain: String,
    /// The share of the plain part's corners that match the print's as the list turns it, in percent.
    pub turned: f64,
    /// The share that match without the listed turn, in percent.
    pub unturned: f64,
    /// Whether so many more match without the turn that it is wrong, and not only in doubt.
    pub wrong: bool,
}

/// A print that does not sit on its plain part.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Outlier {
    /// The print's name.
    pub print: String,
    /// The plain part it stands in as.
    pub plain: String,
    /// How far it reaches beyond the plain part's box, in LDU, on the side where it reaches furthest; 0
    /// when it reaches beyond on none.
    pub beyond: f64,
    /// Whether its box lies wholly apart from the plain part's.
    pub apart: bool,
    /// Its LDraw description.
    pub description: String,
    /// Its category.
    pub category: String,
    /// The path of its own shape inside the build's folder, when it has one.
    pub shape: Option<String>,
    /// Why it has no shape of its own, when it has none.
    pub missing: Option<String>,
}

/// What comparing a print with its plain part found: whether it sits on it, and whether its listed turn is
/// wrong or in doubt.
type Compared = (Option<Outlier>, Option<Doubt>);

/// The box that fits tightly around some points.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds {
    low: Point,
    high: Point,
}

impl Bounds {
    fn of(points: impl Iterator<Item = Point>) -> Self {
        let empty = Self {
            low: [f64::INFINITY; 3],
            high: [f64::NEG_INFINITY; 3],
        };
        points.fold(empty, |bounds, point| Self {
            low: [0, 1, 2].map(|axis| bounds.low[axis].min(point[axis])),
            high: [0, 1, 2].map(|axis| bounds.high[axis].max(point[axis])),
        })
    }

    /// How far this box reaches beyond `other` on the side where it reaches furthest; 0 when inside it.
    fn beyond(&self, other: &Self) -> f64 {
        (0..3)
            .flat_map(|axis| [other.low[axis] - self.low[axis], self.high[axis] - other.high[axis]])
            .fold(0.0, f64::max)
    }

    /// Whether this box and `other` share no point.
    fn is_apart(&self, other: &Self) -> bool {
        (0..3).any(|axis| self.low[axis] > other.high[axis] || other.low[axis] > self.high[axis])
    }
}

/// Compares each print of `library` that stands in as a plain part with that part, by where the names
/// end in the build in `build`, and writes the own shape of each print it lists into that folder. A
/// print is a name that ends at a stand-in and is not itself a rename. Each print the list turns is also
/// compared with its plain part by their corners (TRN-4).
///
/// # Errors
///
/// Fails when the build's names' ends or renames table cannot be read, a plain part, which has a shape,
/// does not resolve, or a listed print's shape cannot be written.
pub fn check(build: &Path, library: &Library) -> Result<Report> {
    let ends = names::read(&build.join(NAMES_FILE))?;
    let renames: HashMap<String, String> = renames::read(&build.join(RENAMES_FILE))?
        .into_iter()
        .map(|rename| (rename.name, rename.to))
        .collect();
    let mut prints: BTreeMap<&str, Vec<(&str, &Placed)>> = BTreeMap::new();
    for (name, end) in &ends {
        if let End::StandIn(placed) = end
            && !renames.contains_key(name)
        {
            prints.entry(&placed.part).or_default().push((name, placed));
        }
    }
    let files = Resolver::new(library);
    let corners = |name: &str| -> Result<Vec<Point>> {
        let resolved = files.resolve(&format!("{name}.dat"))?;
        Ok(resolved
            .triangles
            .iter()
            .flat_map(|triangle| triangle.corners)
            .collect())
    };
    let compared: Vec<(&str, Result<Compared>)> = prints
        .par_iter()
        .map(|(plain, prints)| {
            let plain_points = corners(plain).with_context(|| format!("resolving {plain}"))?;
            Ok(prints
                .par_iter()
                .map(|(print, placed)| {
                    let found = corners(print).map(|print_points| {
                        let plain_points = plain_points.iter().map(|point| moved(point, placed));
                        let doubt = names::listed_turn(print).and_then(|listed| {
                            doubt(print, plain, &print_points, plain_points.clone().collect(), &listed)
                        });
                        (compare(print, plain, &print_points, plain_points), doubt)
                    });
                    (*print, found)
                })
                .collect::<Vec<_>>())
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect();
    let mut report = Report {
        unused_turns: unused_turns(&ends, &renames),
        ..Report::default()
    };
    for (print, found) in compared {
        match found {
            Ok((outlier, doubt)) => {
                report.compared += 1;
                report.outliers.extend(outlier);
                report.turns.extend(doubt);
            }
            Err(error) => {
                report.unresolved.insert(print.to_owned(), format!("{error:#}"));
            }
        }
    }
    report.outliers.sort_by(|a, b| a.print.cmp(&b.print));
    report.turns.sort_by(|a, b| a.print.cmp(&b.print));
    let selected: Vec<Selected> = report
        .outliers
        .iter()
        .map(|outlier| Selected {
            key: format!("{}.dat", outlier.print),
            by: None,
        })
        .collect();
    let shapes = convert::convert(library, &selected, &build.join(PRINTS_FOLDER))?;
    for (outlier, made) in report.outliers.iter_mut().zip(shapes) {
        outlier.description = made.description;
        outlier.category = made.category;
        outlier.shape = made.shape.map(|shape| format!("{PRINTS_FOLDER}/{}", shape.file));
        outlier.missing = made.missing;
    }
    Ok(report)
}

/// Writes what the check found into the build's folder, as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(report: &Report, build: &Path) -> Result<()> {
    let path = build.join(REPORT_FILE);
    let mut text = serde_json::to_string_pretty(report)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Reads what a check wrote into the build's folder.
///
/// # Errors
///
/// Fails when the file cannot be read, or does not hold what the check found.
pub fn read(build: &Path) -> Result<Report> {
    let path = build.join(REPORT_FILE);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} is not a report on the prints", path.display()))
}

/// `print` as an outlier of `plain`, when the box of its `points` reaches more than [`BEYOND_LIMIT`]
/// beyond that of `plain_points`, or lies apart from it.
fn compare(print: &str, plain: &str, points: &[Point], plain_points: impl Iterator<Item = Point>) -> Option<Outlier> {
    let (bounds, other) = (Bounds::of(points.iter().copied()), Bounds::of(plain_points));
    let (beyond, apart) = (bounds.beyond(&other), bounds.is_apart(&other));
    (beyond > BEYOND_LIMIT || apart).then(|| Outlier {
        print: print.to_owned(),
        plain: plain.to_owned(),
        beyond,
        apart,
        ..Outlier::default()
    })
}

/// The listed prints that do not stand in as a plain part by themselves, by where the names end, `ends`,
/// and the part each rename leads to, `renames`, each with why its turn is not used (TRN-6).
fn unused_turns(ends: &BTreeMap<String, End>, renames: &HashMap<String, String>) -> BTreeMap<String, String> {
    names::turned_prints()
        .filter_map(|print| {
            let why = match (renames.get(print), ends.get(print)) {
                (Some(to), _) => format!("it is now a rename to {to}, which its entry may have to move to"),
                (None, None) => "the library has no such part".to_owned(),
                (None, Some(End::StandIn(_))) => return None,
                (None, Some(End::NoShape { reason })) => format!("it draws no shape: {}", reason.as_str()),
                (None, Some(End::Exact | End::Renamed(_))) => "it is not drawn as a plain part".to_owned(),
            };
            Some((print.to_owned(), why))
        })
        .collect()
}

/// Whether the listed turn of `print`, `listed`, is wrong or in doubt, from the corners of the print,
/// `points`, and those of `plain` where the print's end places them, `plain_points`; none when it is right
/// (TRN-4).
fn doubt(print: &str, plain: &str, points: &[Point], plain_points: Vec<Point>, listed: &Matrix) -> Option<Doubt> {
    let corners = distinct(points.to_vec());
    let plain_corners = distinct(plain_points);
    let turned = matching(&plain_corners, &corners);
    if turned >= FITS {
        return None;
    }
    // A rotation's inverse is its transpose, and the listed turn is the last one the print's end applies.
    let back: Matrix = array::from_fn(|at| listed[3 * (at % 3) + at / 3]);
    let unturned: Vec<Point> = plain_corners.iter().map(|point| turn(&back, point)).collect();
    let unturned = matching(&unturned, &corners);
    Some(Doubt {
        print: print.to_owned(),
        plain: plain.to_owned(),
        turned,
        unturned,
        wrong: unturned - turned >= CLEARLY,
    })
}

/// `points` in order along x, each once.
fn distinct(mut points: Vec<Point>) -> Vec<Point> {
    points.sort_by(|a, b| {
        a[0].total_cmp(&b[0])
            .then(a[1].total_cmp(&b[1]))
            .then(a[2].total_cmp(&b[2]))
    });
    points.dedup();
    points
}

/// The share of `corners`, in percent, that lie within [`MATCH`] of one of `others`, which are in order
/// along x.
fn matching(corners: &[Point], others: &[Point]) -> f64 {
    let matched = corners.par_iter().filter(|corner| {
        let first = others.partition_point(|other| other[0] < corner[0] - MATCH);
        others[first..]
            .iter()
            .take_while(|other| other[0] <= corner[0] + MATCH)
            .any(|other| (0..3).map(|axis| (corner[axis] - other[axis]).powi(2)).sum::<f64>() <= MATCH * MATCH)
    });
    percent(matched.count() as u64, corners.len() as u64)
}

/// Where `point`, in a part's coordinates, is in the coordinates of the name that draws it as `placed`.
fn moved(point: &Point, placed: &Placed) -> Point {
    let turned = turn(&placed.rotation, point);
    [0, 1, 2].map(|axis| placed.position[axis] + turned[axis])
}
