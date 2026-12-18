//! CHK-13: whether each print sits on the plain part it stands in as. The print code is cut from the
//! name alone (PTP-2), so each print's bounding box is compared with its plain part's, where the
//! print's end places it: a print that reaches beyond its plain part, or lies apart from it, may have
//! the wrong one. It is reported, with the print's own shape for the review page, and does not fail
//! the build.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::connections::meta::turn;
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

/// What the check found.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// How many prints stand in as a plain part, and were compared with it.
    pub compared: usize,
    /// The prints that do not sit on their plain part, by name.
    pub outliers: Vec<Outlier>,
    /// The prints that could not be compared, since their own files do not resolve, with why.
    pub unresolved: BTreeMap<String, String>,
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
/// print is a name that ends at a stand-in and is not itself a rename.
///
/// # Errors
///
/// Fails when the build's names' ends or renames table cannot be read, a plain part, which has a shape,
/// does not resolve, or a listed print's shape cannot be written.
pub fn check(build: &Path, library: &Library) -> Result<Report> {
    let ends = names::read(&build.join(NAMES_FILE))?;
    let renames: HashSet<String> = renames::read(&build.join(RENAMES_FILE))?
        .into_iter()
        .map(|rename| rename.name)
        .collect();
    let mut prints: BTreeMap<&str, Vec<(&str, &Placed)>> = BTreeMap::new();
    for (name, end) in &ends {
        if let End::StandIn(placed) = end
            && !renames.contains(name)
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
    let compared: Vec<(&str, Result<Option<Outlier>>)> = prints
        .par_iter()
        .map(|(plain, prints)| {
            let plain_points = corners(plain).with_context(|| format!("resolving {plain}"))?;
            Ok(prints
                .par_iter()
                .map(|(print, placed)| {
                    let found = corners(print).map(|print_points| {
                        let plain_points = plain_points.iter().map(|point| moved(point, placed));
                        compare(print, plain, &print_points, plain_points)
                    });
                    (*print, found)
                })
                .collect::<Vec<_>>())
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect();
    let mut report = Report::default();
    for (print, found) in compared {
        match found {
            Ok(outlier) => {
                report.compared += 1;
                report.outliers.extend(outlier);
            }
            Err(error) => {
                report.unresolved.insert(print.to_owned(), format!("{error:#}"));
            }
        }
    }
    report.outliers.sort_by(|a, b| a.print.cmp(&b.print));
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

/// Where `point`, in a part's coordinates, is in the coordinates of the name that draws it as `placed`.
fn moved(point: &Point, placed: &Placed) -> Point {
    let turned = turn(&placed.rotation, point);
    [0, 1, 2].map(|axis| placed.position[axis] + turned[axis])
}
