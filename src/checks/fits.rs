//! Whether tires sit on their wheels, and glass in its frames, where LDraw's assemblies have them, going by
//! the parts' fit points (CHE-1), the points nothing joins (CHE-2), and the pairs the review page draws put
//! together (PAG-1 to PAG-3). Nothing here fails a build: a sources update can move an assembly.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::checks::joints::{Drawn, Pose};
use crate::connections::by_hand::{self, JointKind};
use crate::connections::convert::{LIST_FILE, Written};
use crate::connections::fits::{
    Fits, ON_AXLE, SEAT, TOGETHER, TURNED, apart, from_axle, group, kind, length, line_turned, turned,
};
use crate::connections::inherit::{Connection, through};
use crate::connections::meta::{multiply, turn};
use crate::ldraw::file::{Line, Point};
use crate::ldraw::library::{Library, part_name};
use crate::package::changes::CHANGES_FILE;
use crate::tables::names::{self, End, NAMES_FILE};

/// What the check found, inside the build's folder.
pub const REPORT_FILE: &str = "fits.json";
/// How far, in LDU along any axis, an assembly may have a tire or glass from where the points put it (CHE-1).
const OUT_OF_PLACE: f64 = 1.0;

/// What the check found.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// How many fit points are placed by hand, by what they are on (CHE-4).
    pub placed: BTreeMap<JointKind, usize>,
    /// How many tires and glasses were looked at and left without a point (HAN-4).
    pub without: BTreeMap<JointKind, usize>,
    /// How many pairs of parts the fit points join.
    pub pairs: usize,
    /// How many assemblies hold a pair with a point placed by hand, and were compared.
    pub checked: usize,
    /// How many fit points stand in an assembly that holds their partner already (FUL-1).
    pub filled: usize,
    /// The assemblies that have a tire or glass elsewhere than its points put it (CHE-1).
    pub out_of_place: Vec<OutOfPlace>,
    /// The points placed by hand that no part in the release joins (CHE-2).
    pub alone: Vec<Alone>,
    /// The assemblies whose two halves both have a fit point, but not of one group (CHE-2).
    pub other_groups: Vec<OtherGroups>,
    /// The parts whose points by hand gave way to a point of a group that is not a library group, with those
    /// groups (CHE-2).
    pub unlisted: BTreeMap<String, BTreeSet<Option<String>>>,
    /// The pairs an assembly has together, each once for each assembly, those with no point placed by hand
    /// among them.
    pub together: Vec<Together>,
}

/// A tire or glass that an assembly has elsewhere than its points put it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OutOfPlace {
    /// The assembly.
    pub assembly: String,
    /// The wheel or frame, then the tire or glass.
    pub parts: [String; 2],
    /// Where the assembly has the tire's or glass's point, in its own coordinates.
    pub is_at: Point,
    /// Where the wheel's or frame's point puts it.
    pub put_at: Point,
    /// How far its axle or its pane is turned from there, in degrees.
    pub turned: f64,
}

/// A point placed by hand that no part joins.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alone {
    /// The part.
    pub part: String,
    /// What the point is on.
    pub kind: JointKind,
    /// Its group.
    pub group: String,
}

/// Two parts an assembly has together whose points are not of one group.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OtherGroups {
    /// The assembly.
    pub assembly: String,
    /// The wheel or frame, then the tire or glass.
    pub parts: [String; 2],
    /// Each part's group.
    pub groups: [String; 2],
}

/// Two parts of one group that an assembly has together.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Together {
    /// The wheel or frame, then the tire or glass.
    pub parts: [String; 2],
    /// The assembly.
    pub assembly: String,
    /// Whether it has them where their points put them.
    pub agrees: bool,
}

/// The connections list as this check reads it.
#[derive(Deserialize)]
struct ListView {
    by_hand: by_hand::Report,
    fits: Fits,
    parts: Vec<PartView>,
}

#[derive(Deserialize)]
struct PartView {
    connections: Option<FilledView>,
}

#[derive(Deserialize)]
struct FilledView {
    #[serde(default)]
    filled: usize,
}

/// The change list as the page's pairs read it.
#[derive(Deserialize)]
struct ChangesView {
    previous: Option<String>,
    added: Vec<String>,
    changed: Vec<ChangedView>,
}

#[derive(Deserialize)]
struct ChangedView {
    name: String,
    outputs: Vec<String>,
}

/// A part's fit point, where a file that holds the part has it.
#[derive(Clone, Debug)]
struct Found {
    part: String,
    kind: JointKind,
    point: Connection,
}

impl Found {
    fn group(&self) -> &str {
        self.point.values.get("group").map_or("", String::as_str)
    }
}

/// Finds the fit points of the parts each file holds, a print's being its plain part's.
struct Finder<'a> {
    library: &'a Library,
    fits: &'a Fits,
    names: &'a BTreeMap<String, End>,
    known: HashMap<String, Arc<Vec<Found>>>,
}

impl Finder<'_> {
    /// The fit points of the parts in the file under `key`, in its coordinates. A file that is missing, does
    /// not read, or holds itself gives none: converting it says why.
    fn find(&mut self, key: &str) -> Arc<Vec<Found>> {
        if let Some(known) = self.known.get(key) {
            return Arc::clone(known);
        }
        self.known.insert(key.to_owned(), Arc::default());
        let name = part_name(key);
        let found = if let Some(points) = self.fits.points.get(name) {
            points.iter().filter_map(|point| self.own(name, point)).collect()
        } else if let Some(End::StandIn(plain)) = self.names.get(name) {
            let points = self.find(&format!("{}.dat", plain.part));
            placed(&points, &plain.rotation, &plain.position)
        } else if self.library.is_primitive(key) {
            Vec::new()
        } else {
            let lines = self.library.read(key).map_or_default(|file| file.lines);
            let mut all = Vec::new();
            for line in &lines {
                if let Line::Reference {
                    position,
                    rotation,
                    file,
                    ..
                } = line
                {
                    let points = self.find(&Library::key(file));
                    all.extend(placed(&points, rotation, position));
                }
            }
            all
        };
        let found = Arc::new(found);
        self.known.insert(key.to_owned(), Arc::clone(&found));
        found
    }

    fn own(&self, part: &str, point: &Written) -> Option<Found> {
        let mut own = Connection::by_hand(point);
        own.added = point.added;
        Some(Found {
            part: part.to_owned(),
            kind: kind(point, &self.fits.library_groups)?,
            point: own,
        })
    }
}

/// `points`, as a reference places them.
fn placed(points: &[Found], rotation: &[f64; 9], position: &Point) -> Vec<Found> {
    let place = |found: &Found| {
        Some(Found {
            point: through(&found.point, rotation, position)?,
            ..found.clone()
        })
    };
    points.iter().filter_map(place).collect()
}

/// The wheel that `half`, a tire, is on, or the frame that it, a glass, is in, among the parts of one
/// assembly. A tire is on the nearest wheel along its axle line, and glass in the nearest frame; of the
/// points of one seat, the one of its own group comes first. A tire on no wheel's axle line, which a point
/// typed wrong leaves, is held against the nearest wheel of its group.
fn partner<'a>(half: &Found, all: &'a [Found]) -> Option<&'a Found> {
    let gap = |other: &Found| length(&apart(&half.point.position, &other.point.position));
    let others = || all.iter().filter(|other| half.kind.partner() == Some(other.kind));
    let same_group = |other: &&Found| other.group() == half.group();
    let nearest = |found: &mut dyn Iterator<Item = &'a Found>| found.min_by(|a, b| gap(a).total_cmp(&gap(b)));
    let on_axle = |other: &&Found| {
        let (_, off) = from_axle(&half.point.position, &other.point.position, &other.point.orientation);
        !half.kind.is_rim() || off <= ON_AXLE
    };
    let Some(first) = nearest(&mut others().filter(on_axle)) else {
        return nearest(&mut others().filter(same_group));
    };
    let one_place = if half.kind.is_rim() { SEAT } else { TOGETHER };
    let beside = |other: &&Found| length(&apart(&first.point.position, &other.point.position)) <= one_place;
    nearest(&mut others().filter(on_axle).filter(beside).filter(same_group)).or(Some(first))
}

/// How far `half` is turned from the way its partner's point puts it, in degrees: a tire's axle from the
/// wheel's, either way round, and glass in any direction (CHE-1).
fn turn_between(half: &Found, partner: &Found) -> f64 {
    let (a, b) = (&half.point.orientation, &partner.point.orientation);
    if half.kind.is_rim() {
        line_turned(a, b)
    } else {
        (0..3).map(|at| turned(a, b, at)).fold(0.0, f64::max)
    }
}

/// Checks the fit points of the build in `build`, made from `library`, against every assembly of the library
/// and against each other.
///
/// # Errors
///
/// Fails when the connections list or the names' ends cannot be read.
pub fn check(build: &Path, library: &Library) -> Result<Report> {
    let list: ListView = read_json(&build.join(LIST_FILE))?;
    let ends = names::read(&build.join(NAMES_FILE))?;
    let mut report = Report {
        filled: list
            .parts
            .iter()
            .filter_map(|part| Some(part.connections.as_ref()?.filled))
            .sum(),
        unlisted: list.by_hand.unlisted,
        ..Report::default()
    };
    for without in &list.fits.without {
        *report.without.entry(without.kind).or_default() += 1;
    }
    report.pairs = pairs(&list.fits).len();
    for (part, point, kind) in each(&list.fits).filter(|(_, point, _)| point.added) {
        *report.placed.entry(kind).or_default() += 1;
        let joins = |(_, other, other_kind): (&String, &Written, JointKind)| {
            kind.partner() == Some(other_kind) && group(other) == group(point)
        };
        if !each(&list.fits).any(joins) {
            report.alone.push(Alone {
                part: part.clone(),
                kind,
                group: group(point).to_owned(),
            });
        }
    }
    let mut finder = Finder {
        library,
        fits: &list.fits,
        names: &ends,
        known: HashMap::new(),
    };
    for key in library.parts() {
        let assembly = part_name(key);
        // A print and an old name hold what the part they are drawn as does, which is checked by itself.
        if matches!(ends.get(assembly), Some(End::StandIn(_) | End::Renamed(_))) {
            continue;
        }
        compare(assembly, &finder.find(key), &mut report);
    }
    Ok(report)
}

/// Compares each tire and glass in `all`, the fit points of one assembly, with where its partner's point
/// puts it, into `report`.
fn compare(assembly: &str, all: &[Found], report: &mut Report) {
    let mut compared = false;
    for half in all
        .iter()
        .filter(|found| matches!(found.kind, JointKind::Tire | JointKind::Glass))
    {
        let Some(partner) = partner(half, all) else { continue };
        let parts = [partner.part.clone(), half.part.clone()];
        if partner.group() != half.group() {
            report.other_groups.push(OtherGroups {
                assembly: assembly.to_owned(),
                parts,
                groups: [partner.group().to_owned(), half.group().to_owned()],
            });
            continue;
        }
        let turned = turn_between(half, partner);
        let gap = apart(&half.point.position, &partner.point.position);
        let agrees = turned <= TURNED && gap.iter().all(|gap| gap.abs() <= OUT_OF_PLACE);
        let by_hand = half.point.added || partner.point.added;
        compared |= by_hand;
        if by_hand && !agrees {
            report.out_of_place.push(OutOfPlace {
                assembly: assembly.to_owned(),
                parts: parts.clone(),
                is_at: half.point.position,
                put_at: partner.point.position,
                turned,
            });
        }
        report.together.push(Together {
            parts,
            assembly: assembly.to_owned(),
            agrees,
        });
    }
    report.checked += usize::from(compared);
}

/// Every fit point of `fits`, with its part and its kind.
fn each(fits: &Fits) -> impl Iterator<Item = (&String, &Written, JointKind)> {
    fits.points.iter().flat_map(move |(part, points)| {
        points
            .iter()
            .filter_map(move |point| Some((part, point, kind(point, &fits.library_groups)?)))
    })
}

/// Two parts whose fit points join, the wheel or frame first, with those points.
struct Pair<'a> {
    kind: JointKind,
    points: [&'a Written; 2],
}

/// Every pair of parts the points of `fits` join, by the two parts' names, the wheel or frame first. Two
/// parts that can join in several ways are one pair, by the first point of each, or the first placed by hand
/// of that point's group.
fn pairs(fits: &Fits) -> BTreeMap<[&str; 2], Pair<'_>> {
    let mut pairs = BTreeMap::new();
    for (first, socket, kind) in each(fits).filter(|(.., kind)| matches!(kind, JointKind::Wheel | JointKind::Frame)) {
        for (second, half, _) in
            each(fits).filter(|(_, half, other)| kind.partner() == Some(*other) && group(half) == group(socket))
        {
            let pair = pairs.entry([first.as_str(), second.as_str()]).or_insert(Pair {
                kind,
                points: [socket, half],
            });
            for (known, point) in pair.points.iter_mut().zip([socket, half]) {
                if point.added && !known.added && group(point) == group(known) {
                    *known = point;
                }
            }
        }
    }
    pairs
}

/// A pair across each two sets of tires and wheels that one group holds though no assembly joins them, since
/// they were made one by hand: the first tire by name of each later set on the first wheel by name of the first
/// (PAG-1). `seen` is the pairs an assembly has together.
fn across<'a>(pairs: &BTreeMap<[&'a str; 2], Pair>, seen: &BTreeMap<[&str; 2], (&str, bool)>) -> Vec<[&'a str; 2]> {
    // The wheels, then the tires, of each set of each group.
    let mut groups: BTreeMap<&str, Vec<[BTreeSet<&'a str>; 2]>> = BTreeMap::new();
    for (parts, pair) in pairs {
        if pair.kind != JointKind::Wheel || !seen.contains_key(parts) {
            continue;
        }
        let sets = groups.entry(group(pair.points[0])).or_default();
        let mut joined = parts.map(|part| BTreeSet::from([part]));
        sets.retain(|set| {
            let apart = !(0..2).any(|half| set[half].contains(parts[half]));
            if !apart {
                for half in 0..2 {
                    joined[half].extend(&set[half]);
                }
            }
            apart
        });
        sets.push(joined);
    }
    let mut across = Vec::new();
    for mut sets in groups.into_values() {
        sets.sort_by(|a, b| a[1].cmp(&b[1]));
        let wheel = sets[0][0].first();
        let tires = sets[1..].iter().map(|set| set[1].first());
        across.extend(tires.filter_map(|tire| Some([*wheel?, *tire?])));
    }
    across
}

/// The pairs the review page draws of the build in `build`: every glass in its frame, one tire for each
/// group of wheels, one across groups made one, and every tire, wheel and frame that no assembly has with a
/// partner, each when a point of either part is new, changed or stale; and every pair that an assembly has
/// elsewhere (PAG-1, PAG-3). A part with several partners is drawn with the first by name that an assembly has
/// it with, or else the first by name (PAG-2).
///
/// # Errors
///
/// Fails when the connections list, the change list, the names' ends or what [`check`] wrote cannot be read.
pub fn sample(build: &Path) -> Result<Vec<Drawn>> {
    let list: ListView = read_json(&build.join(LIST_FILE))?;
    let changes: ChangesView = read_json(&build.join(CHANGES_FILE))?;
    let ends = names::read(&build.join(NAMES_FILE))?;
    let report: Report = read(build)?;
    let drawable = |part: &str| matches!(ends.get(part), Some(End::Exact));
    let mut pairs = pairs(&list.fits);
    pairs.retain(|parts, _| parts.iter().all(|part| drawable(part)));
    let mut seen: BTreeMap<[&str; 2], (&str, bool)> = BTreeMap::new();
    for together in &report.together {
        let parts = together.parts.each_ref().map(String::as_str);
        let known = seen.entry(parts).or_insert((&together.assembly, together.agrees));
        if known.1 && !together.agrees {
            *known = (&together.assembly, false);
        }
    }
    let first = |chosen: &dyn Fn(&[&str; 2]) -> bool| {
        let known = pairs.keys().find(|parts| chosen(parts) && seen.contains_key(*parts));
        known.or_else(|| pairs.keys().find(|parts| chosen(parts))).copied()
    };
    let mut wanted: BTreeMap<[&str; 2], &str> = BTreeMap::new();
    let mut want = |parts, why| {
        if let Some(parts) = parts {
            wanted.entry(parts).or_insert(why);
        }
    };
    let mut groups = BTreeSet::new();
    let mut tires: Vec<_> = pairs.iter().filter(|(_, pair)| pair.kind == JointKind::Wheel).collect();
    tires.sort_by_key(|(parts, _)| (parts[1], parts[0]));
    for (parts, pair) in tires {
        if seen.contains_key(parts) && groups.insert(group(pair.points[0])) {
            want(Some(*parts), "one tire for each group of wheels");
        }
    }
    for parts in across(&pairs, &seen) {
        want(Some(parts), "one tire across groups made one");
    }
    for (part, _, kind) in each(&list.fits) {
        let half = usize::from(matches!(kind, JointKind::Tire | JointKind::Glass));
        let of_part = |parts: &[&str; 2]| parts[half] == part;
        if kind == JointKind::Glass {
            want(first(&of_part), "every glass in its frame");
        } else if !seen.keys().any(of_part) {
            want(first(&of_part), "no assembly has it with a partner");
        }
    }
    let stale = &list.by_hand.stale;
    let fresh: BTreeSet<&str> = changes
        .changed
        .iter()
        .filter(|part| part.outputs.iter().any(|output| output == "connections"))
        .map(|part| &part.name)
        .chain(&changes.added)
        .chain(stale.keys())
        .map(String::as_str)
        .collect();
    wanted.retain(|parts, _| changes.previous.is_none() || parts.iter().any(|part| fresh.contains(part)));
    for found in &report.out_of_place {
        if let Some((parts, _)) = pairs.get_key_value(&found.parts.each_ref().map(String::as_str)) {
            wanted.insert(*parts, "an assembly has it elsewhere");
        }
    }
    Ok(wanted
        .into_iter()
        .map(|(parts, why)| draw(parts, &pairs[&parts], seen.get(&parts).copied(), why))
        .collect())
}

/// `pair` put together by its points, the second part see-through. `seen` names an assembly that has the
/// two together, when one does, and says whether it agrees.
fn draw(parts: [&str; 2], pair: &Pair, seen: Option<(&str, bool)>, why: &str) -> Drawn {
    let [socket, half] = pair.points;
    let back = [0, 3, 6, 1, 4, 7, 2, 5, 8].map(|at| half.orientation[at]);
    let rotation = multiply(&socket.orientation, &back);
    let status = match seen {
        Some((assembly, true)) => format!("LDraw's {assembly} has the two together, and agrees"),
        Some((assembly, false)) => format!("LDraw's {assembly} has the two together, but elsewhere"),
        None => "No LDraw assembly has the two together".to_owned(),
    };
    Drawn {
        parts: parts.map(str::to_owned),
        about: format!("Group {}. {status}.", group(socket)),
        why: why.to_owned(),
        poses: vec![Pose {
            label: "together".to_owned(),
            position: apart(&socket.position, &turn(&rotation, &half.position)),
            rotation,
        }],
        see_through: true,
    }
}

/// Writes what the check found into the build's folder.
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

/// Reads what the check wrote into the build's folder.
///
/// # Errors
///
/// Fails when the file cannot be read, or does not hold what the check found.
pub fn read(build: &Path) -> Result<Report> {
    read_json(&build.join(REPORT_FILE))
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
