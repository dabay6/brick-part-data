//! The run report: what a build made and what failed, what its checks found, set against the release
//! before, what became of the tubes, how much the release grew, and how the run went (RUN-3, CHK-14,
//! TCK-3, TCK-4, TRL-5). It is attached to the release beside the archive, not packed in it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result};
use flate2::Compression;
use flate2::write::GzEncoder;
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use crate::checks::fits;
use crate::checks::joints::{self, JointsReport};
use crate::checks::overlap::{self, NoShape, Overlap};
use crate::checks::prints;
use crate::checks::results::{self, Coverage};
use crate::connections::by_hand;
use crate::connections::convert::{self as connections, NO_POINTS};
use crate::connections::tubes;
use crate::grids::convert as grids;
use crate::package::archive::file_name;
use crate::package::changes::CHANGES_FILE;
use crate::package::drawn::{REDRAWN_FILE, Redrawn};
use crate::package::index::{INDEX_FILE, Previous};
use crate::package::lookup::LOOKUP_FILE;
use crate::package::search::SEARCH_FILE;
use crate::package::version::Version;
use crate::references::check::{self as references, REPORT_FILE as REFERENCES_FILE};
use crate::shapes::convert as shapes;
use crate::sources::pins::Pins;
use crate::tables::names::Item;
use crate::tables::renames;

/// The run report, inside the folder the archive is written into.
pub const REPORT_FILE: &str = "run-report.json";
/// How many of the largest files the report lists.
const LARGEST: usize = 10;
/// The finest step between a shape's stored positions, in LDU: a shape with a coarser one is listed.
const FINEST_STEP: f64 = 1.0 / 64.0;
/// The brotli quality the lookup is measured at: the highest, as a server compressing a file once
/// ahead of time uses.
const BROTLI_QUALITY: u32 = 11;
/// The brotli window, as a base-2 logarithm of bytes: the largest the format's usual mode allows.
const BROTLI_WINDOW: u32 = 22;
/// The buffer brotli compresses through, in bytes.
const BROTLI_BUFFER: usize = 4096;
/// How many of the parts whose other points changed the report names (TCK-4).
const OTHER_POINTS_NAMED: usize = 50;

/// The run report.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RunReport {
    /// The release version.
    pub version: String,
    /// The version of the release before, none for the first release.
    pub previous: Option<String>,
    /// Each source's version.
    pub sources: Sources,
    /// How many parts were converted, and how many have each output.
    pub counts: Counts,
    /// Every output a part lacks for a failure, with why (RUN-2). A part the Shadow Library gives no
    /// connection points is not one.
    pub failed: Vec<Failed>,
    /// The parts whose grids are suspect (OUT-5a).
    pub suspect_grids: Vec<String>,
    /// The parts too big for a step of 1/64 LDU, with the step their shapes use (OUT-3).
    pub coarser_steps: BTreeMap<String, f64>,
    /// How many resolved triangles the shapes dropped, by why (CHK-1).
    pub dropped_triangles: BTreeMap<String, u64>,
    /// Every connection point off its part (CHK-4).
    pub points_off_part: Vec<OffPoint>,
    /// The parts with connection points whose own file was updated after the update the Shadow
    /// Library covers, by part, with that update (CHK-4a).
    pub updated_after_shadow: BTreeMap<String, String>,
    /// What became of the points placed by hand: the parts given them, and those stale, lost and no
    /// longer needed (PNT-4).
    pub by_hand: by_hand::Report,
    /// What became of the fit points of tires, wheels, glass and frames (CHE-1 to CHE-4).
    pub fits: fits::Report,
    /// What became of the tubes (TCK-3).
    pub tubes: Tubes,
    /// How many joints have stops, what became of what is set by hand about them, and those whose stops
    /// moved (VER-3).
    pub joints: JointsReport,
    /// The files left out of the renames table, with why, as the tables command wrote them (TBL-4).
    pub renames_left_out: Vec<serde_json::Value>,
    /// The corrections of LDraw's wrong redirects that were not used, by old name, with why, as the tables
    /// command wrote them (RDR-4).
    pub renames_unused_corrections: BTreeMap<String, String>,
    /// The change list in short: how many parts it lists of each kind (PKG-4).
    pub changes: BTreeMap<String, usize>,
    /// What the reference checks found (CHK-2, CHK-2a, CHK-5, CHK-6).
    pub references: References,
    /// The share of the catalog's part numbers that reach a published shape, against the release
    /// before (CHK-8).
    pub coverage: CoverageAgainst,
    /// The catalog's part numbers that draw another part than in the release before (PTP-4).
    pub redrawn: Vec<Redrawn>,
    /// What the overlap check found, against the release before (CHK-7).
    pub overlap: OverlapAgainst,
    /// Whether each print sits on the plain part it stands in as (CHK-13).
    pub prints: prints::Report,
    /// The largest of the parts' files.
    pub largest: Vec<Largest>,
    /// How much the release grew (CHK-14).
    pub growth: Growth,
    /// How the run went.
    pub run: Run,
}

/// What became of the tubes: the tube points written, those left out and dropped, what the rules for
/// tubes do not cover, and whether any other point changed with them (TCK-3, TCK-4).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Tubes {
    /// How many tube points were written.
    pub points: usize,
    /// On how many parts.
    pub parts: usize,
    /// The parts whose file holds only tube points (GTH-8).
    pub only_tubes: Vec<String>,
    /// How many tube points were left out for repeating one before them (GTH-6).
    pub repeats: usize,
    /// How many of those were placed by hand for the part they were left out of (HND-1).
    pub repeats_by_hand: usize,
    /// The tubes a reference took out of shape, and so dropped, by part (GTH-3).
    pub dropped: BTreeMap<String, usize>,
    /// What the rules for tubes do not cover (TUB-5).
    pub finds: tubes::Finds,
    /// The parts whose points other than tube points are not those of the release before; none when the
    /// build was given no release before (TCK-4).
    pub other_points: Option<OtherPoints>,
}

/// The parts whose points other than tube points are not those of the release before, in content or in
/// order (TCK-4).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct OtherPoints {
    /// How many parts.
    pub parts: usize,
    /// The first of them, by name.
    pub first: Vec<String>,
}

/// How much the release grew: the lookup's size and the search file's, the archive's size and the wall
/// time against the release before's, how many parts KND-1 newly converts and how many of those have
/// connection points, and which printed parts are converted as their own shape (CHK-14, FND-8).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Growth {
    /// The lookup's size.
    pub lookup: Sizes,
    /// The search file's size.
    pub search: Sizes,
    /// The archive's size, in bytes.
    pub archive_bytes: u64,
    /// The release before's archive's size, in bytes, when its files were given.
    pub previous_archive_bytes: Option<u64>,
    /// The release before's wall time, in seconds, when its run report was given and says it.
    pub previous_seconds: Option<f64>,
    /// The parts converted by each of KND-1's items, a part two items convert counted under the
    /// first.
    pub new_parts: BTreeMap<Item, NewParts>,
    /// The printed parts converted as their own shape (KND-1 item 3), by name.
    pub printed_only: Vec<String>,
}

/// A file's size, in bytes: as it is, with gzip at its best, and with brotli at its best.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Sizes {
    /// As it is.
    pub raw: u64,
    /// With gzip.
    pub gzip: u64,
    /// With brotli.
    pub brotli: u64,
}

/// How many parts one of KND-1's items converts, and how many of them have connection points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct NewParts {
    /// The parts it converts.
    pub parts: usize,
    /// Those with connection points.
    pub with_connections: usize,
}

/// What the release before measured: its archive's size and its wall time (CHK-14).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Before {
    /// Its archive's size, in bytes.
    pub archive_bytes: Option<u64>,
    /// Its wall time, in seconds.
    pub seconds: Option<f64>,
}

/// What the release before measured, from the folder its downloaded files are in, `assets`: the size
/// of its archive, named for its version `version`, and the wall time its run report gives, if it
/// gives one.
///
/// # Errors
///
/// Fails when the version is not one, or the archive or the run report cannot be read.
pub fn before(assets: &Path, version: &str) -> Result<Before> {
    let archive = assets.join(file_name(Version::parse(version)?));
    let bytes = fs::metadata(&archive)
        .with_context(|| format!("reading {}", archive.display()))?
        .len();
    let report: serde_json::Value = read(&assets.join(REPORT_FILE))?;
    Ok(Before {
        archive_bytes: Some(bytes),
        seconds: report["run"]["seconds"].as_f64(),
    })
}

/// The size of `bytes` as they are, with gzip and with brotli.
fn sizes(bytes: &[u8]) -> Result<Sizes> {
    let mut gzip = GzEncoder::new(Vec::new(), Compression::best());
    gzip.write_all(bytes)?;
    let gzip = gzip.finish()?;
    let mut brotli = brotli::CompressorWriter::new(Vec::new(), BROTLI_BUFFER, BROTLI_QUALITY, BROTLI_WINDOW);
    brotli.write_all(bytes)?;
    let brotli = brotli.into_inner();
    Ok(Sizes {
        raw: u64::try_from(bytes.len())?,
        gzip: u64::try_from(gzip.len())?,
        brotli: u64::try_from(brotli.len())?,
    })
}

/// The version of each source, from the pins.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Sources {
    /// The sources release.
    pub release: String,
    /// The last LDraw update the library holds.
    pub ldraw: String,
    /// The Shadow Library's commit, its date and the last LDraw update it covers.
    pub shadow: String,
    /// The day Rebrickable's files were downloaded.
    pub rebrickable: String,
    /// The day the set models were downloaded.
    pub models: String,
}

/// How many parts were converted, and how many have each output.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    /// Every converted part.
    pub parts: usize,
    /// Those with a shape.
    pub shapes: usize,
    /// Those with connection points.
    pub connections: usize,
    /// Those with a solid grid.
    pub grids: usize,
    /// How many files the archive holds (TRL-5).
    pub archive_files: usize,
    /// How many names the lookup holds (TRL-5).
    pub lookup_names: usize,
    /// How many parts to pick the search file holds (FND-8).
    pub search_parts: usize,
    /// How many numbers its `numbers` leads to parts (FND-8).
    pub search_numbers: usize,
    /// How many numbers the lists of its `without_print` hold (FND-8).
    pub search_without_print: usize,
}

/// An output a part lacks, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Failed {
    /// The part.
    pub part: String,
    /// The output: `shape`, `connections` or `grid`.
    pub output: String,
    /// Why it lacks it.
    pub reason: String,
}

/// A connection point off its part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OffPoint {
    /// The part.
    pub part: String,
    /// The point's place in the part's list.
    pub point: u64,
    /// Why it is off the part.
    pub reason: String,
}

/// What the reference checks found.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct References {
    /// Each reference and placement, as the reference checks wrote them.
    #[serde(flatten)]
    pub report: references::Report,
    /// How many shape references the spikes' Python converter still made, of how many (CHK-2a).
    pub made_by_python: [usize; 2],
}

/// The coverage, and the release before's.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CoverageAgainst {
    /// This build's.
    #[serde(flatten)]
    pub coverage: Coverage,
    /// The release before's share, in percent.
    pub previous_percent: Option<f64>,
}

/// What the overlap check found, names with no shape included, and what is new since the release
/// before.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OverlapAgainst {
    /// What it found.
    #[serde(flatten)]
    pub report: overlap::Report,
    /// The release before's share, in percent.
    pub previous_percent: Option<f64>,
    /// The overlapping pairs the release before did not have; none for the first release.
    pub new: Vec<Overlap>,
    /// The release before's names with no shape on the set models, counted by why, when it counted them
    /// (CHK-12).
    pub previous_no_shape: Option<BTreeMap<String, NoShape>>,
}

/// One of the largest files.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Largest {
    /// Its path inside the archive's folder.
    pub file: String,
    /// Its size in bytes.
    pub bytes: u64,
}

/// How the run went: its wall time, the processor and threads it ran on, and its peak memory.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Run {
    /// The wall time, in seconds.
    pub seconds: f64,
    /// The processor, when it could be told.
    pub processor: Option<String>,
    /// How many threads the conversion ran on.
    pub threads: usize,
    /// The most memory the program held at once, in bytes, when it could be told.
    pub peak_memory_bytes: Option<u64>,
}

impl Run {
    /// How the run that started at `started` has gone so far. The processor and the peak memory are
    /// read from Linux's `/proc`, and are none elsewhere.
    #[must_use]
    pub fn measure(started: Instant) -> Self {
        Self {
            seconds: started.elapsed().as_secs_f64(),
            processor: fs::read_to_string("/proc/cpuinfo")
                .ok()
                .and_then(|text| processor(&text)),
            threads: rayon::current_num_threads(),
            peak_memory_bytes: fs::read_to_string("/proc/self/status")
                .ok()
                .and_then(|text| peak_memory(&text)),
        }
    }
}

/// The processor's name, from the text of Linux's `/proc/cpuinfo`: its first `model name`.
#[must_use]
pub fn processor(cpuinfo: &str) -> Option<String> {
    cpuinfo.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        (key.trim() == "model name").then(|| value.trim().to_owned())
    })
}

/// The most memory the process has held at once, in bytes, from the text of Linux's
/// `/proc/self/status`: its `VmHWM` line, in kB.
#[must_use]
pub fn peak_memory(status: &str) -> Option<u64> {
    let line = status.lines().find_map(|line| line.strip_prefix("VmHWM:"))?;
    let kilobytes: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    kilobytes.checked_mul(1024)
}

/// The index as the run report reads it.
#[derive(Deserialize)]
struct IndexView {
    version: String,
    sources: Pins,
    parts: Vec<PartView>,
}

/// The parts of an index, this build's or an earlier release's.
#[derive(Deserialize)]
struct PartsView {
    parts: Vec<PartView>,
}

#[derive(Deserialize)]
struct PartView {
    name: String,
    shape: Option<FileView>,
    connections: Option<FileView>,
    grid: Option<FileView>,
    #[serde(default)]
    missing: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct FileView {
    file: String,
}

/// What became of the points placed by hand, and what the rules for tubes do not cover, as the
/// connections list gives them.
#[derive(Deserialize)]
struct ConnectionsView {
    by_hand: by_hand::Report,
    tube_finds: tubes::Finds,
}

/// What the search file holds, as far as the run report counts it.
#[derive(Deserialize)]
struct SearchView {
    parts: BTreeMap<String, String>,
    numbers: BTreeMap<String, Vec<String>>,
    without_print: BTreeMap<String, Vec<String>>,
}

/// The run report of the build in `build`, from what each of its steps wrote there and the archive it
/// wrote at `archive`, set against the index of the release before, `previous`, and what that release
/// measured, `before`.
///
/// # Errors
///
/// Fails when a file a step writes, or the archive, is missing or does not read.
pub fn build(build: &Path, previous: Option<&Previous>, run: Run, archive: &Path, before: Before) -> Result<RunReport> {
    let index: IndexView = read(&build.join(INDEX_FILE))?;
    let sources = index.sources;
    let references: references::Report = read(&build.join(REFERENCES_FILE))?;
    let (python, shapes) = references.made_by_python();
    let overlap = overlap::read(build)?;
    let tables: serde_json::Value = read(&build.join(renames::REPORT_FILE))?;
    let changes: serde_json::Value = read(&build.join(CHANGES_FILE))?;
    let list: ConnectionsView = read(&build.join(connections::LIST_FILE))?;
    let lookup_file = build.join(LOOKUP_FILE);
    let lookup = fs::read(&lookup_file).with_context(|| format!("reading {}", lookup_file.display()))?;
    let names: serde_json::Value =
        serde_json::from_slice(&lookup).with_context(|| format!("reading {}", lookup_file.display()))?;
    let lookup = sizes(&lookup)?;
    let archive_bytes = fs::metadata(archive)
        .with_context(|| format!("reading {}", archive.display()))?
        .len();
    let archive_files = File::open(archive)
        .map_err(anyhow::Error::from)
        .and_then(|file| Ok(ZipArchive::new(file)?.len()))
        .with_context(|| format!("reading {}", archive.display()))?;
    let mut report = RunReport {
        version: index.version,
        previous: previous.map(|previous| previous.version.clone()),
        sources: Sources {
            release: sources.release,
            ldraw: sources.ldraw.version,
            shadow: format!(
                "commit {} of {}, covering LDraw up to {}",
                sources.shadow.commit, sources.shadow.date, sources.shadow.covers
            ),
            rebrickable: sources.rebrickable.version,
            models: sources.models.version,
        },
        counts: Counts {
            archive_files,
            lookup_names: names["names"].as_object().map_or(0, serde_json::Map::len),
            ..Counts::default()
        },
        failed: Vec::new(),
        suspect_grids: Vec::new(),
        coarser_steps: BTreeMap::new(),
        dropped_triangles: BTreeMap::new(),
        points_off_part: Vec::new(),
        updated_after_shadow: BTreeMap::new(),
        by_hand: list.by_hand,
        fits: fits::read(build)?,
        tubes: Tubes {
            finds: list.tube_finds,
            ..Tubes::default()
        },
        joints: joints::report(build, sizes)?,
        renames_left_out: tables["left_out"].as_array().cloned().unwrap_or_default(),
        renames_unused_corrections: BTreeMap::deserialize(&tables["unused_corrections"])
            .with_context(|| format!("{} lists no unused corrections", renames::REPORT_FILE))?,
        changes: ["added", "removed", "renamed", "changed", "dropped_renames"]
            .into_iter()
            .map(|kind| (kind.to_owned(), changes[kind].as_array().map_or(0, Vec::len)))
            .collect(),
        references: References {
            report: references,
            made_by_python: [python, shapes],
        },
        coverage: CoverageAgainst {
            coverage: results::coverage(build)?,
            previous_percent: previous.map(|previous| previous.checks.coverage.percent),
        },
        redrawn: read(&build.join(REDRAWN_FILE))?,
        overlap: OverlapAgainst {
            new: previous.map_or_else(Vec::new, |previous| new_overlaps(previous, &overlap.overlapping)),
            previous_percent: previous.map(|previous| previous.checks.overlap.percent),
            previous_no_shape: previous.and_then(|previous| previous.checks.no_shape.clone()),
            report: overlap,
        },
        prints: prints::read(build)?,
        largest: Vec::new(),
        growth: Growth {
            lookup,
            archive_bytes,
            previous_archive_bytes: before.archive_bytes,
            previous_seconds: before.seconds,
            ..Growth::default()
        },
        run,
    };
    let files = count_parts(index.parts, &mut report);
    report.largest = largest(build, files)?;
    read_lists(build, &mut report)?;
    read_search(build, &mut report)?;
    Ok(report)
}

/// Reads into `report` how many parts and numbers the search file holds, and its size (FND-8).
fn read_search(build: &Path, report: &mut RunReport) -> Result<()> {
    let path = build.join(SEARCH_FILE);
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    let search: SearchView = serde_json::from_slice(&bytes).with_context(|| format!("reading {}", path.display()))?;
    report.counts.search_parts = search.parts.len();
    report.counts.search_numbers = search.numbers.len();
    report.counts.search_without_print = search.without_print.values().map(Vec::len).sum();
    report.growth.search = sizes(&bytes)?;
    Ok(())
}

/// The overlapping pairs in `now` that the release before, `previous`, did not have.
fn new_overlaps(previous: &Previous, now: &[Overlap]) -> Vec<Overlap> {
    let before: BTreeSet<(&str, &[String; 2])> = previous
        .checks
        .overlap
        .overlapping
        .iter()
        .map(|overlap| (overlap.model.as_str(), &overlap.parts))
        .collect();
    now.iter()
        .filter(|overlap| !before.contains(&(overlap.model.as_str(), &overlap.parts)))
        .cloned()
        .collect()
}

/// Counts the parts with each output into `report`, and lists every output each part lacks for a
/// failure. Returns the parts' files.
fn count_parts(parts: Vec<PartView>, report: &mut RunReport) -> Vec<String> {
    let mut files = Vec::new();
    for part in parts {
        report.counts.parts += 1;
        for (output, file, count) in [
            ("shape", &part.shape, &mut report.counts.shapes),
            ("connections", &part.connections, &mut report.counts.connections),
            ("grid", &part.grid, &mut report.counts.grids),
        ] {
            if let Some(file) = file {
                *count += 1;
                files.push(file.file.clone());
            } else if let Some(reason) = part.missing.get(output).filter(|reason| *reason != NO_POINTS) {
                report.failed.push(Failed {
                    part: part.name.clone(),
                    output: output.to_owned(),
                    reason: reason.clone(),
                });
            }
        }
    }
    files
}

/// Reads into `report` what the shapes, grids and connections commands listed of each part: the
/// coarser steps and dropped triangles, the suspect grids, the points off their parts, the parts updated
/// after the Shadow Library and what became of each part's tubes, and the parts KND-1 converts, by item,
/// with connection points or not.
fn read_lists(build: &Path, report: &mut RunReport) -> Result<()> {
    let mut converted_by: BTreeMap<String, Item> = BTreeMap::new();
    for part in listed(build, shapes::LIST_FILE)? {
        if let Ok(item) = serde_json::from_value::<Item>(part["converted_by"].clone()) {
            converted_by.insert(name(&part), item);
        }
        let shape = &part["shape"];
        if let Some(step) = shape["step"].as_f64().filter(|step| *step > FINEST_STEP) {
            report.coarser_steps.insert(name(&part), step);
        }
        for dropped in ["zero_area", "duplicates"] {
            *report.dropped_triangles.entry(dropped.to_owned()).or_default() += shape[dropped].as_u64().unwrap_or(0);
        }
    }
    for part in listed(build, grids::LIST_FILE)? {
        if part["grid"]["suspect"].as_bool() == Some(true) {
            report.suspect_grids.push(name(&part));
        }
    }
    for part in listed(build, connections::LIST_FILE)? {
        let points = &part["connections"];
        if let Some(item) = converted_by.get(&name(&part)).filter(|_| points.is_object()) {
            report.growth.new_parts.entry(*item).or_default().with_connections += 1;
        }
        for off in points["off_part"].as_array().into_iter().flatten() {
            report.points_off_part.push(OffPoint {
                part: name(&part),
                point: off["point"].as_u64().unwrap_or_default(),
                reason: off["reason"].as_str().unwrap_or_default().to_owned(),
            });
        }
        if let Some(update) = points["updated_after_shadow"].as_str() {
            report.updated_after_shadow.insert(name(&part), update.to_owned());
        }
        count_tubes(&part, &mut report.tubes);
    }
    for (name, item) in converted_by {
        report.growth.new_parts.entry(item).or_default().parts += 1;
        if item == Item::PrintedOnly {
            report.growth.printed_only.push(name);
        }
    }
    Ok(())
}

/// Adds to `tubes` what the connections command listed of one part's tubes (TCK-3).
fn count_tubes(part: &serde_json::Value, tubes: &mut Tubes) {
    let listed = &part["tubes"];
    let count = |field: &str| {
        listed[field]
            .as_u64()
            .and_then(|count| usize::try_from(count).ok())
            .unwrap_or(0)
    };
    let points = count("points");
    tubes.points += points;
    tubes.parts += usize::from(points > 0);
    if points > 0 && part["connections"]["points"].as_u64() == listed["points"].as_u64() {
        tubes.only_tubes.push(name(part));
    }
    tubes.repeats += count("repeats");
    tubes.repeats_by_hand += listed["repeats_by_hand"].as_array().map_or(0, Vec::len);
    if count("dropped") > 0 {
        tubes.dropped.insert(name(part), count("dropped"));
    }
}

/// The parts whose points other than tube points are not those of the release before, whose unpacked
/// archive is in `before`: a part with a connection file in both whose other points differ in content or
/// in order, a part that lost its file, and a part that gained one holding a point that is no tube point.
/// It is reported and fails no build: a later release may change other points on purpose (TCK-4).
///
/// # Errors
///
/// Fails when an index, or a connection file one of them names, cannot be read.
pub fn other_points(build: &Path, before: &Path) -> Result<OtherPoints> {
    let (now, was) = (connection_files(build)?, connection_files(before)?);
    let names: BTreeSet<&String> = now.keys().chain(was.keys()).collect();
    let mut other = OtherPoints::default();
    for name in names {
        let differs = match (was.get(name), now.get(name)) {
            (Some(was), Some(now)) => not_tubes(&before.join(was))? != not_tubes(&build.join(now))?,
            (Some(_), None) => true,
            (None, Some(now)) => !not_tubes(&build.join(now))?.is_empty(),
            (None, None) => false,
        };
        if differs {
            other.parts += 1;
            if other.first.len() < OTHER_POINTS_NAMED {
                other.first.push(name.clone());
            }
        }
    }
    Ok(other)
}

/// The connection file of each part that has one, by the part's name, from the index in `folder`.
fn connection_files(folder: &Path) -> Result<BTreeMap<String, String>> {
    let index: PartsView = read(&folder.join(INDEX_FILE))?;
    Ok(index
        .parts
        .into_iter()
        .filter_map(|part| Some((part.name, part.connections?.file)))
        .collect())
}

/// The points of the connection file at `path` that are not tube points, in the order it holds them.
fn not_tubes(path: &Path) -> Result<Vec<serde_json::Value>> {
    let file: serde_json::Value = read(path)?;
    let points = file["points"].as_array().cloned().unwrap_or_default();
    Ok(points
        .into_iter()
        .filter(|point| point["type"] != tubes::KIND)
        .collect())
}

/// Writes the report into `out`, the folder the archive is written into, as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write(report: &RunReport, out: &Path) -> Result<()> {
    let path = out.join(REPORT_FILE);
    let mut text = serde_json::to_string_pretty(report)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// The `LARGEST` largest of `files` inside `build`, largest first.
fn largest(build: &Path, files: Vec<String>) -> Result<Vec<Largest>> {
    let mut sized = Vec::with_capacity(files.len());
    for file in files {
        let path = build.join(&file);
        let bytes = fs::metadata(&path)
            .with_context(|| format!("reading {}", path.display()))?
            .len();
        sized.push(Largest { file, bytes });
    }
    sized.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.file.cmp(&b.file)));
    sized.truncate(LARGEST);
    Ok(sized)
}

/// The parts a step listed in its list file.
fn listed(build: &Path, file: &str) -> Result<Vec<serde_json::Value>> {
    let list: serde_json::Value = read(&build.join(file))?;
    Ok(list["parts"].as_array().cloned().unwrap_or_default())
}

fn name(part: &serde_json::Value) -> String {
    part["name"].as_str().unwrap_or_default().to_owned()
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
}
