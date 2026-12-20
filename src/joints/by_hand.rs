//! What is set by hand about joints: the pairs whose stops are known, which a build is checked against
//! (VER-1, VER-7), and the corrections that replace what a build works out (FIX-1 to FIX-4). Both rest
//! on the LDraw files their parts were made from, kept beside the points placed by hand.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::connections::by_hand::{SOURCES_FILE, Sources};
use crate::joints::ball::{BALL, BallPoint, DIRECTIONS, FREE};
use crate::joints::convert::{Hinge, Reason, Stops};
use crate::joints::hinge::Way;
use crate::joints::row::{SAME_PLACE, distance, unit};
use crate::joints::tilts::{Ball, Limit};
use crate::ldraw::file::Point;
use crate::ldraw::library::Library;
use crate::references::files::changed;

/// The file, inside the folder of what is set by hand, that holds the checks and the corrections.
pub const STOPS_FILE: &str = "stops.json";

/// What is set by hand about joints.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByHand {
    /// The pairs whose stops are known.
    pub checks: Vec<Check>,
    /// The corrections.
    pub corrections: Vec<Correction>,
    /// The pairs whose balls' tilts are known.
    #[serde(default)]
    pub ball_checks: Vec<BallCheck>,
    /// The corrections of ball joints.
    #[serde(default)]
    pub ball_corrections: Vec<BallCorrection>,
    /// The ball points whose `out` is corrected, which the connections command puts in.
    #[serde(default)]
    pub outs: Vec<Out>,
}

/// A pair whose stops are known: every joint of its two parts has one free range.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    /// The two parts' names, the first half's first.
    pub parts: [String; 2],
    /// How they go together.
    pub way: Way,
    /// The lowest and the highest angle the range may start at.
    pub start: [i32; 2],
    /// The lowest and the highest angle it may end at.
    pub end: [i32; 2],
}

/// A correction of one joint, one way of going together.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Correction {
    /// The two halves, the first half first.
    pub halves: [Place; 2],
    /// The gap the first half's finger goes in, when it is a single finger.
    #[serde(default)]
    pub gap: Option<usize>,
    /// How the halves go together.
    pub way: Way,
    /// The free ranges, or `by-hand` when what is worked out is not to be trusted.
    pub stops: Stops,
    /// Why it is corrected.
    pub why: String,
}

/// A pair whose ball's tilts are known: every joint of its two parts has them.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BallCheck {
    /// The two parts' names, the ball's first.
    pub parts: [String; 2],
    /// The least and the most it may tilt, by direction.
    pub tilts: BTreeMap<usize, [i32; 2]>,
}

/// A correction of one ball joint.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BallCorrection {
    /// The two halves, the ball first.
    pub halves: [Place; 2],
    /// The tilts, or `by-hand` when what is worked out is not to be trusted.
    pub tilts: Limit,
    /// Why it is corrected.
    pub why: String,
}

/// A correction of the way a ball's stem leaves it, or a socket opens.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Out {
    /// The ball point.
    pub point: Place,
    /// The way, in the part's coordinates, of any length.
    pub out: Point,
    /// Why it is corrected.
    pub why: String,
}

/// A connection point, named by what does not move when a part's list of points changes.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    /// The part's name.
    pub part: String,
    /// The point's type.
    #[serde(rename = "type")]
    pub kind: String,
    /// Where it is, in the part's coordinates.
    pub position: Point,
}

/// What became of the checks and the corrections in a build.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// What each check found.
    pub checks: Vec<Outcome>,
    /// The joints and the ball points corrected.
    pub corrected: Vec<String>,
    /// Of those, the ones whose parts' files have changed since, with those files.
    pub stale: BTreeMap<String, Vec<String>>,
    /// The corrections left out, since the build has no such joint or point and its parts' files have changed,
    /// with those files.
    pub lost: BTreeMap<String, Vec<String>>,
}

/// What a check found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    /// The two parts' names, the first half's first.
    pub parts: [String; 2],
    /// How they go together; none for a ball joint, which goes together one way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub way: Option<Way>,
    /// The parts' files that have changed since the check was made.
    pub stale: Vec<String>,
    /// What is wrong, if anything.
    pub problem: Option<String>,
}

impl Report {
    /// Whether a pair whose files have not changed came out wrong.
    #[must_use]
    pub fn fails(&self) -> bool {
        self.checks
            .iter()
            .any(|check| check.problem.is_some() && check.stale.is_empty())
    }

    /// Files the correction `label`, whose parts' files `changes` names have changed and which names `found`
    /// joints or points of the build, under what became of it (FIX-3, FIX-4).
    fn file(&mut self, label: String, changes: Vec<String>, found: usize) -> Result<()> {
        match found {
            0 if changes.is_empty() => bail!(
                "{label} is corrected by hand, but is no joint or ball point, and none of its files changed: \
                 the entry is wrong"
            ),
            0 => {
                self.lost.insert(label, changes);
            }
            1 => {
                if !changes.is_empty() {
                    self.stale.insert(label.clone(), changes);
                }
                self.corrected.push(label);
            }
            _ => bail!("{label} is corrected by hand, but is more than one joint"),
        }
        Ok(())
    }
}

impl ByHand {
    /// Every part a check or a correction names.
    #[must_use]
    pub fn parts(&self) -> BTreeSet<String> {
        let checked = self.checks.iter().flat_map(|check| &check.parts);
        let balls_checked = self.ball_checks.iter().flat_map(|check| &check.parts);
        let corrected = self.corrections.iter().flat_map(|correction| &correction.halves);
        let balls_corrected = self.ball_corrections.iter().flat_map(|correction| &correction.halves);
        let outs = self.outs.iter().map(|out| &out.point);
        let places = corrected.chain(balls_corrected).chain(outs).map(|place| &place.part);
        checked.chain(balls_checked).chain(places).cloned().collect()
    }
}

impl Correction {
    /// The joint it corrects and the way, in words.
    #[must_use]
    pub fn label(&self) -> String {
        let [first, second] = &self.halves;
        let gap = self.gap.map_or_else(String::new, |gap| format!(", gap {gap}"));
        format!("{} with {}{gap}, {}", first.label(), second.label(), self.way.name())
    }

    fn corrects(&self, hinge: &Hinge) -> bool {
        let mut halves = self.halves.iter().zip(&hinge.parts).zip(&hinge.positions);
        self.gap == hinge.gap
            && hinge.stops(self.way).is_some()
            && halves.all(|((half, part), position)| half.names(part, "fgr", position))
    }
}

impl BallCorrection {
    /// The joint it corrects, in words.
    #[must_use]
    pub fn label(&self) -> String {
        let [ball, socket] = &self.halves;
        format!("{} with {}", ball.label(), socket.label())
    }

    fn corrects(&self, joint: &Ball) -> bool {
        let mut halves = self.halves.iter().zip(&joint.parts).zip(&joint.positions);
        halves.all(|((half, part), position)| half.names(part, BALL, position))
    }
}

impl Out {
    /// The ball point it corrects, in words.
    #[must_use]
    pub fn label(&self) -> String {
        format!("the `out` of {}", self.point.label())
    }
}

impl Place {
    fn label(&self) -> String {
        format!("{} at {:?}", self.part, self.position)
    }

    /// Whether it names the point of type `kind` at `position` in `part`, give or take what a point can move
    /// by when its part's file changes.
    pub(crate) fn names(&self, part: &str, kind: &str, position: &Point) -> bool {
        self.kind == kind && self.part == part && distance(&self.position, position) <= SAME_PLACE
    }
}

/// Reads what is set by hand about joints in `folder`.
///
/// # Errors
///
/// Fails when the file cannot be read, or a correction gives stops that are neither free ranges as a
/// release holds them nor `by-hand`, tilts that are neither 16 from 0 to 180 nor `by-hand`, or an `out` that
/// points no way; or when a check names a direction there is not.
pub fn read(folder: &Path) -> Result<ByHand> {
    let path = folder.join(STOPS_FILE);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let by_hand: ByHand = serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))?;
    for correction in &by_hand.corrections {
        let good = match &correction.stops {
            Stops::Free(ranges) => *ranges == [[0, 360]] || are_ranges(ranges),
            Stops::Unknown(reason) => *reason == Reason::ByHand,
        };
        if !good {
            bail!(
                "{}: the stops of {} are neither free ranges nor `by-hand`",
                path.display(),
                correction.label()
            );
        }
    }
    for correction in &by_hand.ball_corrections {
        let good = match &correction.tilts {
            Limit::Tilts(tilts) => tilts.iter().all(|tilt| (0..=FREE).contains(tilt)),
            Limit::Unknown(reason) => *reason == Reason::ByHand,
        };
        if !good {
            bail!(
                "{}: the tilts of {} are neither from 0 to {FREE} nor `by-hand`",
                path.display(),
                correction.label()
            );
        }
    }
    if let Some(out) = by_hand.outs.iter().find(|out| unit(out.out).is_none()) {
        bail!("{}: {} points no way", path.display(), out.label());
    }
    for check in &by_hand.ball_checks {
        if let Some(direction) = check.tilts.keys().find(|direction| **direction >= DIRECTIONS) {
            bail!(
                "{}: {} with {} is checked in direction {direction}, but there are {DIRECTIONS}, from 0",
                path.display(),
                check.parts[0],
                check.parts[1]
            );
        }
    }
    Ok(by_hand)
}

/// Whether `ranges` are free ranges as STP-3 gives them: in order and apart, each starting from -180 to
/// 179 and ending above its start, none reaching round to the first.
fn are_ranges(ranges: &[[i32; 2]]) -> bool {
    let starts_next = ranges.iter().skip(1).map(|[start, _]| *start);
    ranges.first().is_some_and(|[first, _]| {
        ranges
            .iter()
            .zip(starts_next.chain([first.saturating_add(360)]))
            .all(|([start, end], next)| (-180..180).contains(start) && start < end && *end < next)
    })
}

/// Checks `hinges` and `balls`, as the build worked them out, against the pairs whose stops are known, then
/// puts the corrections in. `sources` gives the files each part was made from when they were set, and `points`
/// the build's ball points, whose corrected `out`s are in already.
///
/// # Errors
///
/// Fails when a part has no files in `sources`, when a correction names no joint or point though its parts'
/// files are unchanged, or more than one joint, or when a file cannot be read.
pub fn settle(
    by_hand: &ByHand,
    sources: &Sources,
    library: &Library,
    hinges: &mut [Hinge],
    balls: &mut [Ball],
    points: &BTreeMap<String, Vec<BallPoint>>,
) -> Result<Report> {
    let changes = |parts: &[&String]| -> Result<Vec<String>> {
        let mut files = BTreeMap::new();
        for part in parts {
            let Some(own) = sources.get(*part) else {
                bail!("{part} is set by hand, but {SOURCES_FILE} lacks its files: run `by-hand record --part {part}`");
            };
            files.extend(own);
        }
        changed(files.into_iter().map(|(key, sha)| (key, Some(sha))), library, "")
    };
    let mut report = Report::default();
    for check in &by_hand.checks {
        let [first, second] = &check.parts;
        report.checks.push(Outcome {
            parts: check.parts.clone(),
            way: Some(check.way),
            stale: changes(&[first, second])?,
            problem: problem(check, hinges),
        });
    }
    for check in &by_hand.ball_checks {
        let [ball, socket] = &check.parts;
        report.checks.push(Outcome {
            parts: check.parts.clone(),
            way: None,
            stale: changes(&[ball, socket])?,
            problem: ball_problem(check, balls),
        });
    }
    for correction in &by_hand.corrections {
        let [first, second] = &correction.halves;
        let mut found: Vec<&mut Hinge> = hinges.iter_mut().filter(|hinge| correction.corrects(hinge)).collect();
        report.file(correction.label(), changes(&[&first.part, &second.part])?, found.len())?;
        for hinge in &mut found {
            hinge.correct(correction.way, correction.stops.clone());
        }
    }
    for correction in &by_hand.ball_corrections {
        let [ball, socket] = &correction.halves;
        let mut found: Vec<&mut Ball> = balls.iter_mut().filter(|joint| correction.corrects(joint)).collect();
        report.file(correction.label(), changes(&[&ball.part, &socket.part])?, found.len())?;
        for joint in &mut found {
            joint.tilts = correction.tilts.clone();
            joint.by_hand = true;
        }
    }
    for out in &by_hand.outs {
        let point = &out.point;
        let mut own = points.get(&point.part).into_iter().flatten();
        // A part can hold one ball point twice: both are corrected.
        let found = own.any(|ball| ball.out_by_hand && point.names(&point.part, BALL, &ball.position));
        report.file(out.label(), changes(&[&point.part])?, usize::from(found))?;
    }
    Ok(report)
}

/// What is wrong with the joints of the pair `check` names, if anything.
fn problem(check: &Check, hinges: &[Hinge]) -> Option<String> {
    let within = |[low, high]: [i32; 2], angle: i32| (low..=high).contains(&angle);
    let mut joints = hinges.iter().filter(|hinge| hinge.parts == check.parts).peekable();
    if joints.peek().is_none() {
        return Some("they make no joint".to_owned());
    }
    joints.find_map(|hinge| {
        let stops = hinge.stops(check.way);
        let holds = matches!(stops, Some(Stops::Free(ranges))
            if matches!(ranges[..], [[start, end]] if within(check.start, start) && within(check.end, end)));
        (!holds).then(|| {
            format!(
                "free at {}, not from {:?} to {:?}",
                stops.map_or_else(|| "nothing".to_owned(), Stops::in_words),
                check.start,
                check.end
            )
        })
    })
}

/// What is wrong with the joints of the pair `check` names, if anything.
fn ball_problem(check: &BallCheck, balls: &[Ball]) -> Option<String> {
    let mut joints = balls.iter().filter(|joint| joint.parts == check.parts).peekable();
    if joints.peek().is_none() {
        return Some("they make no joint".to_owned());
    }
    joints.find_map(|joint| {
        let holds = matches!(&joint.tilts, Limit::Tilts(tilts)
        if check.tilts.iter().all(|(direction, [low, high])| {
            tilts.get(*direction).is_some_and(|tilt| (low..=high).contains(&tilt))
        }));
        (!holds).then(|| format!("tilts {}, not {:?}", joint.tilts.in_words(), check.tilts))
    })
}
