//! CHK-7: the solid grids checked on real set models. In each model, every pair of placed parts
//! whose boxes meet and whose grids line up cube for cube is checked, and the share of those pairs
//! that share a cube is reported. It fails the build only above the limit committed in the limits
//! file; with no limit committed, it reports and does not fail. Each placed part is the part its name
//! ends at, as the lookup gives it (CHK-17), and the names that end at no shape are counted, by why
//! (CHK-12).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::checks::models;
use crate::connections::meta::{multiply, turn};
use crate::grids::convert::{GRIDS_FOLDER, LIST_FILE};
use crate::grids::fill::Grid;
use crate::grids::overlap::{Placement, align, shared};
use crate::ldraw::file::Point;
use crate::tables::names::{self, End, NAMES_FILE, Placed};

/// The file, inside the build's folder, that the check writes.
pub const REPORT_FILE: &str = "overlap.json";
/// The committed limits file, at the repository's root.
pub const LIMITS_FILE: &str = "limits.json";
/// Why a name a model does not carry has no shape when the lookup does not hold it either; the other
/// reasons are the lookup's own.
pub const UNKNOWN: &str = "unknown";
/// Why a placed part is skipped when the model carries its file itself.
pub const CARRIED: &str = "the model carries it itself";
/// Why a placed part is skipped when it is published without a grid.
pub const NO_GRID: &str = "its grid is withheld";
/// Why a pair of parts whose boxes meet is skipped when their grids do not line up.
pub const NOT_ALIGNED: &str = "the two grids do not line up";

/// The committed limits.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    /// The highest share of checked pairs that may overlap, in percent; none until the first build's
    /// share is measured and a limit committed. It is stated even then, as `null`.
    #[serde(deserialize_with = "Option::deserialize")]
    pub overlap_percent: Option<f64>,
}

/// Reads the committed limits.
///
/// # Errors
///
/// Fails when the file cannot be read, or does not hold the limits.
pub fn read_limits(path: &Path) -> Result<Limits> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} does not hold the limits", path.display()))
}

/// What the check found.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// The share of checked pairs that share a cube, in percent; 0 when none was checked.
    pub percent: f64,
    /// How many pairs were checked.
    pub checked: u64,
    /// The pairs that share a cube, by model and the two parts' names.
    pub overlapping: Vec<Overlap>,
    /// The limit the share was held to, when one is committed.
    pub limit: Option<f64>,
    /// The pairs whose boxes meet that were not checked, counted by why.
    pub skipped_pairs: BTreeMap<String, u64>,
    /// The placed parts left out of every pair, counted by why: a part with no shape by the reason its
    /// name gives.
    pub skipped_parts: BTreeMap<String, u64>,
    /// The names the models place that have no shape, counted by why (CHK-12).
    pub no_shape: BTreeMap<String, NoShape>,
    /// Each model, and what was found in it.
    pub models: Vec<ModelOutcome>,
}

/// How many of the names the models place have no shape, for one reason.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoShape {
    /// How many names.
    pub names: u64,
    /// How many times the models place them.
    pub placed: u64,
}

/// Two parts that share a cube where a model places them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Overlap {
    /// The model's file name.
    pub model: String,
    /// The two parts' names, sorted.
    pub parts: [String; 2],
    /// How many times the model places the two so.
    pub pairs: u64,
}

/// What was found in one model.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelOutcome {
    /// The model's file name.
    pub name: String,
    /// How many parts it places.
    pub placed: usize,
    /// How many of them have no shape: a reader finds none for their names.
    pub no_shape: u64,
    /// How many pairs were checked.
    pub checked: u64,
    /// How many of them share a cube.
    pub overlapping: u64,
    /// Why the model could not be checked, when it could not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

impl Report {
    /// Whether the build fails: a limit is committed and the share is above it (RUN-2).
    #[must_use]
    pub fn fails(&self) -> bool {
        self.limit.is_some_and(|limit| self.percent > limit)
    }

    /// How many pairs share a cube.
    #[must_use]
    pub fn overlapping_pairs(&self) -> u64 {
        self.overlapping.iter().map(|overlap| overlap.pairs).sum()
    }
}

/// A placed part with a grid: its grid, and where it is placed.
struct Solid {
    name: String,
    placement: Placement,
    grid: Arc<Grid>,
    low: Point,
    high: Point,
}

/// Checks the set models `names`, kept in `models`, with the grids in `build` and where each name ends
/// there, held to `limits`. A print is checked as its plain part, where its end places it. A model that
/// cannot be read is listed with why, and the rest are checked.
///
/// # Errors
///
/// Fails when the build's grid list, its names' ends or a grid it lists cannot be read.
pub fn check(build: &Path, models: &Path, names: &[String], limits: Limits) -> Result<Report> {
    let ends = names::read(&build.join(NAMES_FILE))?;
    let listed = listed(build)?;
    let mut grids: HashMap<String, Arc<Grid>> = HashMap::new();
    let mut report = Report {
        limit: limits.overlap_percent,
        ..Report::default()
    };
    let mut overlapping: BTreeMap<(String, [String; 2]), u64> = BTreeMap::new();
    let mut shapeless: BTreeSet<(&str, String)> = BTreeSet::new();
    for model in names {
        let path = models.join(model);
        let placed = fs::read(&path)
            .with_context(|| format!("reading {}", path.display()))
            .and_then(|bytes| models::read(&String::from_utf8_lossy(&bytes)));
        let mut outcome = ModelOutcome {
            name: model.clone(),
            placed: 0,
            no_shape: 0,
            checked: 0,
            overlapping: 0,
            problem: None,
        };
        let placed = match placed {
            Ok(placed) => placed,
            Err(error) => {
                outcome.problem = Some(format!("{error:#}"));
                report.models.push(outcome);
                continue;
            }
        };
        outcome.placed = placed.len();
        let mut solids = Vec::new();
        for part in placed {
            let (name, placement) = match drawn(&part, &ends) {
                Ok(drawn) => drawn,
                Err(why) => {
                    *report.skipped_parts.entry(why.to_owned()).or_default() += 1;
                    if why != CARRIED {
                        outcome.no_shape += 1;
                        report.no_shape.entry(why.to_owned()).or_default().placed += 1;
                        shapeless.insert((why, part.name));
                    }
                    continue;
                }
            };
            if listed.get(&name) != Some(&true) {
                *report.skipped_parts.entry(NO_GRID.to_owned()).or_default() += 1;
                continue;
            }
            let grid = if let Some(grid) = grids.get(&name) {
                Arc::clone(grid)
            } else {
                let grid = Arc::new(read_grid(build, &name)?);
                grids.insert(name.clone(), Arc::clone(&grid));
                grid
            };
            solids.push(solid(name, placement, grid));
        }
        for (i, a) in solids.iter().enumerate() {
            for b in &solids[i + 1..] {
                if !(0..3).all(|axis| a.low[axis] <= b.high[axis] && b.low[axis] <= a.high[axis]) {
                    continue;
                }
                let Some(aligned) = align(&a.placement, &b.placement) else {
                    *report.skipped_pairs.entry(NOT_ALIGNED.to_owned()).or_default() += 1;
                    continue;
                };
                outcome.checked += 1;
                if shared(&a.grid, &b.grid, &aligned) > 0 {
                    outcome.overlapping += 1;
                    let mut parts = [a.name.clone(), b.name.clone()];
                    parts.sort();
                    *overlapping.entry((model.clone(), parts)).or_default() += 1;
                }
            }
        }
        report.checked += outcome.checked;
        report.models.push(outcome);
    }
    report.overlapping = overlapping
        .into_iter()
        .map(|((model, parts), pairs)| Overlap { model, parts, pairs })
        .collect();
    for (why, _) in shapeless {
        report.no_shape.entry(why.to_owned()).or_default().names += 1;
    }
    report.percent = percent(report.overlapping_pairs(), report.checked);
    Ok(report)
}

/// `part` as a share of `whole`, in percent; 0 when `whole` is 0.
#[must_use]
pub fn percent(part: u64, whole: u64) -> f64 {
    if whole == 0 {
        return 0.0;
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "counts of parts and pairs are far below 2^52, where f64 stops being exact"
    )]
    let share = 100.0 * part as f64 / whole as f64;
    share
}

/// Writes the report into the build's folder, as JSON.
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

/// Reads the report a check wrote into the build's folder.
///
/// # Errors
///
/// Fails when the file cannot be read, or does not hold a report.
pub fn read(build: &Path) -> Result<Report> {
    let path = build.join(REPORT_FILE);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} is not an overlap report", path.display()))
}

/// Each part the grids command listed, by name, and whether it has a grid.
fn listed(build: &Path) -> Result<HashMap<String, bool>> {
    #[derive(Deserialize)]
    struct Listed {
        name: String,
        grid: Option<serde_json::Value>,
    }
    #[derive(Deserialize)]
    struct List {
        parts: Vec<Listed>,
    }
    let path = build.join(LIST_FILE);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let list: List =
        serde_json::from_str(&text).with_context(|| format!("{} is not a list of parts", path.display()))?;
    Ok(list
        .parts
        .into_iter()
        .map(|part| (part.name, part.grid.is_some()))
        .collect())
}

fn read_grid(build: &Path, name: &str) -> Result<Grid> {
    let path = build.join(GRIDS_FOLDER).join(format!("{name}.grid"));
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    Grid::from_bytes(&bytes).with_context(|| format!("reading {}", path.display()))
}

/// The part drawn for `part`, a part a model places, by where its name ends in `ends`, and where that
/// part sits in the model; or why none is.
fn drawn(part: &models::Placed, ends: &BTreeMap<String, End>) -> Result<(String, Placement), &'static str> {
    if part.carried {
        return Err(CARRIED);
    }
    match ends.get(&part.name) {
        Some(End::Exact) => Ok((part.name.clone(), part.placement)),
        Some(End::Renamed(placed) | End::StandIn(placed)) => Ok((placed.part.clone(), moved(&part.placement, placed))),
        Some(End::NoShape { reason }) => Err(reason.as_str()),
        None => Err(UNKNOWN),
    }
}

/// Where the part a name draws in its place sits, when the name is placed at `at`.
fn moved(at: &Placement, placed: &Placed) -> Placement {
    let offset = turn(&at.rotation, &placed.position);
    Placement {
        position: [0, 1, 2].map(|axis| at.position[axis] + offset[axis]),
        rotation: multiply(&at.rotation, &placed.rotation),
    }
}

/// A placed part with its grid, and its box in the model's coordinates: the grid's box grown by
/// the layer of cubes the fill took off, so it holds the part's shape, placed.
fn solid(name: String, placement: Placement, grid: Arc<Grid>) -> Solid {
    let low = grid.origin.map(|value| f64::from(value) - 1.5);
    let high = [0, 1, 2].map(|axis| f64::from(grid.origin[axis]) + f64::from(grid.size[axis]) + 0.5);
    let mut placed_low = [f64::INFINITY; 3];
    let mut placed_high = [f64::NEG_INFINITY; 3];
    for corner in 0..8 {
        let point = [0, 1, 2].map(|axis| {
            if corner & (1 << axis) == 0 {
                low[axis]
            } else {
                high[axis]
            }
        });
        let turned = turn(&placement.rotation, &point);
        for axis in 0..3 {
            let value = placement.position[axis] + turned[axis];
            placed_low[axis] = placed_low[axis].min(value);
            placed_high[axis] = placed_high[axis].max(value);
        }
    }
    Solid {
        name,
        placement,
        grid,
        low: placed_low,
        high: placed_high,
    }
}
