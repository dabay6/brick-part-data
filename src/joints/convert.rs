//! Working out every hinge joint of a build: which parts make one and the stops of each; what working out a
//! ball joint shares with that; and the list the package command and the checks read both kinds from
//! (STP-1, STP-6, STP-8).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::connections::convert::{LIST_FILE as CONNECTIONS_LIST, Written};
use crate::grids::convert::LIST_FILE as GRIDS_LIST;
use crate::grids::fill::{Filled, Flooded, Grid, flooded};
use crate::joints::by_hand::Report;
use crate::joints::half::{Half, PER_LDU, hollow};
use crate::joints::hinge::{self, Way};
use crate::joints::pairs::{Pair, pairs};
use crate::joints::row::Row;
use crate::joints::tilts::Ball;
use crate::ldraw::file::Point;
use crate::ldraw::library::Library;
use crate::ldraw::resolve::Resolver;
use crate::shapes::convert::LIST_FILE as SHAPES_LIST;

/// The list of joints, inside the output folder: a working file, not in the archive.
pub const LIST_FILE: &str = "joints.json";
/// The most cubes of STP-2's solid a part's bounding box may hold: more, and its joints are not worked
/// out (STP-6). At a byte a cube, the largest takes 3 GB while it is filled in.
pub const CUBE_LIMIT: u64 = 3_000_000_000;
/// The most cubes a part may hold to be filled in beside others, one a thread, so that four at once stay
/// well inside the memory of the runner that builds a release.
const TOGETHER_LIMIT: u64 = 500_000_000;
/// How wide, in degrees, a locking hinge's free range may be and still be no more than one click (STP-8).
const ONE_CLICK: i32 = 22;

/// Why a joint's stops are not worked out (STP-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// A ball point has no `out`, so there is no way to say how its halves go together.
    NoDirection,
    /// A half has no solid to trust.
    NoSolid,
    /// The halves meet at every angle, or all but a few.
    Blocked,
    /// The drawn teeth of a locking hinge hold it at one click, or a ball catches on its drawn socket.
    Catches,
    /// A half is too big to fill in.
    Skipped,
    /// A correction says its stops are not to be trusted.
    ByHand,
}

impl Reason {
    /// Its name, as a release gives it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::NoDirection => "no-direction",
            Self::NoSolid => "no-solid",
            Self::Blocked => "blocked",
            Self::Catches => "catches",
            Self::Skipped => "skipped",
            Self::ByHand => "by-hand",
        }
    }
}

/// What is known of where a joint stops, one way of going together: its free ranges, in degrees, or why
/// they are not worked out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Stops {
    /// Its free ranges, each from its first angle to its last.
    Free(Vec<[i32; 2]>),
    /// Why they are not worked out.
    Unknown(Reason),
}

impl Stops {
    /// What is known, in words: the free ranges, or the reason there are none.
    #[must_use]
    pub fn in_words(&self) -> String {
        match self {
            Self::Free(ranges) => {
                let ranges: Vec<String> = ranges.iter().map(|[start, end]| format!("{start} to {end}")).collect();
                ranges.join(" and ")
            }
            Self::Unknown(reason) => format!("no known angle (`{}`)", reason.name()),
        }
    }

    /// What a count of joints files them under: `stops`, `free` when the hinge never stops, or the reason
    /// they are not worked out.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Free(ranges) if *ranges == [[0, 360]] => "free",
            Self::Free(_) => "stops",
            Self::Unknown(reason) => reason.name(),
        }
    }
}

/// A hinge joint and its stops.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hinge {
    /// The two parts' names, the first half's first.
    pub parts: [String; 2],
    /// Each half's point, by its place in its part's connection file, from 0.
    pub points: [usize; 2],
    /// Where those points are, each in its part's coordinates.
    pub positions: [Point; 2],
    /// The gap of the second half's row the first half's finger goes in, from 0, when it is a single
    /// finger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<usize>,
    /// Its stops with the two y directions the same way.
    pub same: Stops,
    /// Its stops with them opposite ways, when the halves go together so too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opposite: Option<Stops>,
    /// The ways whose stops were set by hand.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by_hand: Vec<Way>,
}

impl Hinge {
    /// What is known of its stops when its halves go together `way`; none when they do not go so.
    #[must_use]
    pub fn stops(&self, way: Way) -> Option<&Stops> {
        match way {
            Way::Same => Some(&self.same),
            Way::Opposite => self.opposite.as_ref(),
        }
    }

    /// Each way its halves go together, with what is known of its stops.
    pub fn ways(&self) -> impl Iterator<Item = (Way, &Stops)> {
        [Way::Same, Way::Opposite]
            .into_iter()
            .filter_map(|way| Some((way, self.stops(way)?)))
    }

    /// Puts `stops`, set by hand, in place of what was worked out for `way` (FIX-2).
    pub(crate) fn correct(&mut self, way: Way, stops: Stops) {
        match way {
            Way::Same => self.same = stops,
            Way::Opposite => self.opposite = Some(stops),
        }
        if !self.by_hand.contains(&way) {
            self.by_hand.push(way);
        }
    }
}

/// Every joint of a build, as its list holds them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Joints {
    /// The hinge joints, sorted by their parts, their points and their gap.
    pub hinges: Vec<Hinge>,
    /// The ball joints, sorted by their parts and their points.
    pub balls: Vec<Ball>,
    /// What became of the checks and the corrections.
    pub by_hand: Report,
    /// How long working them out took, in seconds.
    pub seconds: f64,
}

/// How many joints of a kind there are, and how many of each way they go together have stops, never
/// stop (`free`), or are not worked out, by reason.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    /// The joints.
    pub joints: usize,
    /// The ways, by what is known of their stops.
    pub ways: BTreeMap<String, usize>,
}

/// A part's entry in the lists the other commands wrote.
#[derive(Deserialize)]
struct Listed {
    name: String,
    shape: Option<serde_json::Value>,
    connections: Option<File>,
    grid: Option<File>,
}

#[derive(Deserialize)]
struct File {
    file: String,
    #[serde(default)]
    suspect: bool,
}

#[derive(Deserialize)]
struct List {
    parts: Vec<Listed>,
}

#[derive(Deserialize)]
struct PointsFile {
    points: Vec<Written>,
}

/// The rows of one part, each as the other half meets it.
type Halves = Vec<Result<Arc<Half>, Reason>>;

/// The rows of fingers of each part of the build in `build` that has a shape.
///
/// # Errors
///
/// Fails when a list or a connection file cannot be read.
pub fn rows(build: &Path) -> Result<BTreeMap<String, Vec<Row>>> {
    points(build, Row::read)
}

/// What `take` makes of the points of each part of the build in `build` that has a shape, given each one's
/// place in its connection file. A part it makes nothing of is left out.
///
/// # Errors
///
/// Fails when a list or a connection file cannot be read.
pub(crate) fn points<P>(build: &Path, take: impl Fn(usize, &Written) -> Option<P>) -> Result<BTreeMap<String, Vec<P>>> {
    let shaped: BTreeSet<String> = read::<List>(&build.join(SHAPES_LIST))?
        .parts
        .into_iter()
        .filter(|part| part.shape.is_some())
        .map(|part| part.name)
        .collect();
    let mut found = BTreeMap::new();
    for part in read::<List>(&build.join(CONNECTIONS_LIST))?.parts {
        let Some(file) = part.connections.filter(|_| shaped.contains(&part.name)) else {
            continue;
        };
        let taken: Vec<P> = read::<PointsFile>(&build.join(&file.file))?
            .points
            .iter()
            .enumerate()
            .filter_map(|(at, point)| take(at, point))
            .collect();
        if !taken.is_empty() {
            found.insert(part.name, taken);
        }
    }
    Ok(found)
}

/// Works out every hinge joint of the build in `build`, whose parts are in `library`, sorted by its parts,
/// its points and its gap.
///
/// # Errors
///
/// Fails when a file the other commands wrote cannot be read, or a part no longer resolves.
pub fn work_out(library: &Library, build: &Path) -> Result<Vec<Hinge>> {
    let rows = rows(build)?;
    let pairs = pairs(&rows);
    let used = pairs
        .iter()
        .flat_map(|pair| [pair.first.0.as_str(), pair.second.0.as_str()])
        .collect();
    let halves = fill_in(library, build, &used, |part, filled, grid| {
        let mut made: Vec<(f64, Arc<Half>)> = Vec::new();
        let mut halves = Halves::new();
        for row in &rows[part] {
            if hollow(filled, grid, |place| row.is_near(place)) {
                halves.push(Err(Reason::NoSolid));
                continue;
            }
            let allowance = row.allowance();
            let known = made.iter().position(|(other, _)| other.total_cmp(&allowance).is_eq());
            let known = known.unwrap_or_else(|| {
                made.push((allowance, Arc::new(Half::new(filled, allowance))));
                made.len() - 1
            });
            halves.push(Ok(Arc::clone(&made[known].1)));
        }
        halves
    })?;
    Ok(pairs.par_iter().map(|pair| stops(pair, &rows, &halves)).collect())
}

/// Fills in each of the parts `used` names, of the build in `build`, and gives what `make` makes of it: from
/// its name, the part filled in, and its solid grid. A part has the reason instead when it has no grid to
/// trust, or is too big (STP-6).
///
/// # Errors
///
/// Fails when a grid or their list cannot be read, or a part no longer resolves.
pub(crate) fn fill_in<'a, T: Send>(
    library: &Library,
    build: &Path,
    used: &BTreeSet<&'a str>,
    make: impl Fn(&str, &Filled, &Grid) -> T + Sync,
) -> Result<BTreeMap<&'a str, Result<T, Reason>>> {
    let grids: BTreeMap<String, File> = read::<List>(&build.join(GRIDS_LIST))?
        .parts
        .into_iter()
        .filter_map(|part| Some((part.name, part.grid?)))
        .collect();
    let resolver = Resolver::new(library);
    let within = |part: &str, limit: u64| -> Result<Result<T, Reason>> {
        let Some(grid) = grids.get(part).filter(|grid| !grid.suspect) else {
            return Ok(Err(Reason::NoSolid));
        };
        let path = build.join(&grid.file);
        let grid = Grid::from_bytes(&fs::read(&path).with_context(|| format!("reading {}", path.display()))?)?;
        let part_shape = resolver.resolve(&format!("{part}.dat"))?;
        Ok(match flooded(&part_shape.triangles, PER_LDU, limit)? {
            Flooded::Filled(filled) => Ok(make(part, &filled, &grid)),
            Flooded::TooBig(_) => Err(Reason::Skipped),
        })
    };
    let mut parts: BTreeMap<&str, Result<T, Reason>> = used
        .par_iter()
        .map(|part| Ok((*part, within(part, TOGETHER_LIMIT)?)))
        .collect::<Result<_>>()?;
    for (part, made) in parts
        .iter_mut()
        .filter(|(_, made)| matches!(made, Err(Reason::Skipped)))
    {
        *made = within(part, CUBE_LIMIT)?;
    }
    Ok(parts)
}

fn stops(pair: &Pair, rows: &BTreeMap<String, Vec<Row>>, halves: &BTreeMap<&str, Result<Halves, Reason>>) -> Hinge {
    let Pair { first, second, gap } = pair;
    let (first_row, second_row) = (&rows[&first.0][first.1], &rows[&second.0][second.1]);
    let offset = gap.map_or(0.0, |gap| second_row.gaps()[gap].0);
    let half = |(part, at): &(String, usize)| match &halves[part.as_str()] {
        Ok(halves) => halves[*at].as_ref().map_err(|reason| *reason),
        Err(reason) => Err(*reason),
    };
    let work_out = |way: Way| {
        let (a, b) = match (half(first), half(second)) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(reason), _) | (_, Err(reason)) => return Stops::Unknown(reason),
        };
        let free = hinge::free(a, b, |angle| {
            hinge::place(
                (first_row, first_row.middle),
                (second_row, second_row.place(offset)),
                way,
                angle,
            )
        });
        let ranges = hinge::ranges(&free);
        if ranges.is_empty() {
            Stops::Unknown(Reason::Blocked)
        } else if first_row.locking() && ranges.iter().all(|[start, end]| end - start <= ONE_CLICK) {
            Stops::Unknown(Reason::Catches)
        } else {
            Stops::Free(ranges)
        }
    };
    Hinge {
        parts: [first.0.clone(), second.0.clone()],
        points: [first_row.point, second_row.point],
        positions: [first_row.position, second_row.position],
        gap: *gap,
        same: work_out(Way::Same),
        opposite: (gap.is_some() || first_row.reads_both_ways()).then(|| work_out(Way::Opposite)),
        by_hand: Vec::new(),
    }
}

/// Counts `hinges`, and each way they go together by what is known of its stops.
#[must_use]
pub fn count(hinges: &[Hinge]) -> Counts {
    let mut counts = Counts {
        joints: hinges.len(),
        ..Counts::default()
    };
    for (_, stops) in hinges.iter().flat_map(Hinge::ways) {
        *counts.ways.entry(stops.kind().to_owned()).or_default() += 1;
    }
    counts
}

/// Writes the list of joints into `out`, as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_list(joints: &Joints, out: &Path) -> Result<()> {
    let path = out.join(LIST_FILE);
    let mut text = serde_json::to_string(joints)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Reads the list of joints of the build in `build`.
///
/// # Errors
///
/// Fails when the file cannot be read or does not hold one.
pub fn read_list(build: &Path) -> Result<Joints> {
    read(&build.join(LIST_FILE))
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
