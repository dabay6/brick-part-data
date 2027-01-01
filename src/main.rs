//! The command-line program: one command for every step, run the same way locally and in the
//! workflows (RUN-1).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use brick_part_data::checks::report::{self as run_report, Before, Run};
use brick_part_data::checks::sample::{self, Candidates};
use brick_part_data::checks::{fits as fits_check, joints as joints_check, overlap, prints, results, review};
use brick_part_data::connections::by_hand;
use brick_part_data::connections::convert::{self as connections_convert, ByHand, NO_POINTS};
use brick_part_data::connections::fits;
use brick_part_data::grids::convert as grids_convert;
use brick_part_data::joints::{by_hand as stops_by_hand, convert as joints_convert, tilts};
use brick_part_data::ldraw::library::Library;
use brick_part_data::package::{
    archive as release, changes, colors, credits, drawn, index, joints as package_joints, lookup, search,
};
use brick_part_data::references::check as references_check;
use brick_part_data::shapes::convert;
use brick_part_data::sources::archive::{self, Limits};
use brick_part_data::sources::pins::{self, PinInputs};
use brick_part_data::tables::catalog;
use brick_part_data::tables::names::{self, End, Selected};
use brick_part_data::tables::renames::{self, Rename, Renames};
use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Keep and check the sources a build reads.
    #[command(subcommand)]
    Sources(SourcesCommand),
    /// Convert the files selected for conversion (plain parts and assemblies, obsolete parts, the
    /// helper files a rename leads to, and printed parts with no plain part) into checked GLB shapes,
    /// and list them.
    Shapes {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder to write the shapes and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part to convert, by name, such as 3001; repeat for more. Every file selected for
        /// conversion when none is given.
        #[arg(long = "part")]
        parts: Vec<String>,
        /// The renames table the `tables` command wrote, whose renames select the helper files they
        /// lead to; worked out from the library alone when none is given.
        #[arg(long)]
        renames: Option<PathBuf>,
    },
    /// Gather each converted part's connection points from the Shadow Library, check them against its
    /// shape, and list them.
    Connections {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The unpacked Shadow Library: the folder holding its `parts` and `p`.
        #[arg(long)]
        shadow: PathBuf,
        /// The pins file, which says the last LDraw update the Shadow Library covers.
        #[arg(long)]
        pins: PathBuf,
        /// The folder of what is set by hand, which holds points the Shadow Library lacks and corrects the
        /// way a ball point points out.
        #[arg(long, default_value = BY_HAND)]
        by_hand: PathBuf,
        /// The folder to write the connection points and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part, by name, such as 3001; repeat for more. Every file selected for conversion when
        /// none is given.
        #[arg(long = "part")]
        parts: Vec<String>,
        /// The renames table the `tables` command wrote, whose renames select the helper files they
        /// lead to; worked out from the library alone when none is given.
        #[arg(long)]
        renames: Option<PathBuf>,
    },
    /// Fill each converted part's shape into a solid grid of 1 LDU cubes, and list them.
    Grids {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder to write the grids and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part, by name, such as 3001; repeat for more. Every file selected for conversion when
        /// none is given.
        #[arg(long = "part")]
        parts: Vec<String>,
        /// The renames table the `tables` command wrote, whose renames select the helper files they
        /// lead to; worked out from the library alone when none is given.
        #[arg(long)]
        renames: Option<PathBuf>,
    },
    /// Work out every hinge joint and ball joint two converted parts can make and where it stops, check the
    /// pairs whose stops are known, put in what is corrected by hand, and list them. Fails, once the list is
    /// written, when a pair whose files have not changed does not stop where it should.
    Joints {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder of what is set by hand, which holds the known stops and the corrections.
        #[arg(long, default_value = BY_HAND)]
        by_hand: PathBuf,
        /// The folder the shapes, connections and grids commands wrote into, to write the list into.
        #[arg(long)]
        build: PathBuf,
    },
    /// Write the renames table, where every name a design can use ends and the catalog table, from the
    /// LDraw library, Rebrickable's files and the shapes list.
    Tables {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder holding Rebrickable's five files, as the sources release keeps them.
        #[arg(long)]
        rebrickable: PathBuf,
        /// The list the `shapes` command wrote, which says which parts have a shape.
        #[arg(long)]
        shapes: PathBuf,
        /// The previous release's renames table, whose renames are carried forward.
        #[arg(long)]
        previous: Option<PathBuf>,
        /// The folder to write the tables into.
        #[arg(long)]
        out: PathBuf,
    },
    /// Package a build as a release: write its index, lookup, search file, color table, change list,
    /// credits, readme and license texts into the build's folder, then the archive and its `SHA256SUMS`. Fails,
    /// once all is written, when the lookup lacks a name a design can use, holds an entry that leads
    /// nowhere, or does not agree with the index.
    Package {
        /// The folder the shapes, connections, grids, joints and tables commands wrote into.
        #[arg(long)]
        build: PathBuf,
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The unpacked Shadow Library: the folder holding its `parts` and `p`.
        #[arg(long)]
        shadow: PathBuf,
        /// The pins file of the sources the build read.
        #[arg(long)]
        pins: PathBuf,
        /// The release version, MAJOR.MINOR.PATCH.
        #[arg(long)]
        version: String,
        /// The index of the release before this one, in its unpacked archive, beside its catalog
        /// table, its lookup and its joints; none for the first release.
        #[arg(long)]
        previous: Option<PathBuf>,
        /// The folder to write the archive and its `SHA256SUMS` into.
        #[arg(long)]
        out: PathBuf,
    },
    /// Compare a build with the committed references, or remake a reference.
    #[command(subcommand)]
    References(ReferencesCommand),
    /// Keep up what is set by hand.
    #[command(subcommand)]
    ByHand(ByHandCommand),
    /// Check the solid grids on the set models, count the names they place that have no shape, and
    /// write what was found into the build's folder. Fails when a limit is committed and the share of
    /// checked pairs that share a cube is above it.
    Overlap {
        /// The folder the grids and tables commands wrote into.
        #[arg(long)]
        build: PathBuf,
        /// The folder holding the set models, as the sources release keeps them.
        #[arg(long)]
        models: PathBuf,
        /// The pins file, which names the set models.
        #[arg(long)]
        pins: PathBuf,
        /// The committed limits.
        #[arg(long, default_value = overlap::LIMITS_FILE)]
        limits: PathBuf,
    },
    /// Compare each print's bounding box with that of the plain part it stands in as, and write the
    /// prints that do not sit on theirs, with their own shapes, into the build's folder. Fails when a
    /// print listed as turned from its plain part no longer is.
    Prints {
        /// The folder the tables command wrote into.
        #[arg(long)]
        build: PathBuf,
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
    },
    /// Build a release from the kept sources: check them against their pins, unpack them, run every
    /// step and check, package the release, and write the run report and the review page beside it.
    /// Fails, once all is written, when a part differs from a reference that is not stale, a
    /// placement is wrong, the share of overlapping pairs is above the committed limit, the lookup
    /// lacks a name, leads one nowhere, or does not agree with the index, 3660 does not end at an
    /// exact shape, a pair whose stops are known does not stop there, or a print listed as turned from
    /// its plain part no longer is.
    Build(BuildArgs),
}

#[derive(Args)]
struct BuildArgs {
    /// The folder holding the kept sources, as the sources release keeps them.
    #[arg(long)]
    sources: PathBuf,
    /// The pins file of those sources.
    #[arg(long)]
    pins: PathBuf,
    /// The release version, MAJOR.MINOR.PATCH.
    #[arg(long)]
    version: String,
    /// The unpacked archive of the release before this one: the folder holding its index, renames
    /// table, catalog table, lookup and joints. None for the first release.
    #[arg(long)]
    previous: Option<PathBuf>,
    /// The folder the release before's files were downloaded into, holding its archive and its run
    /// report, whose sizes and wall time this build's run report is set against.
    #[arg(long, requires = "previous")]
    previous_assets: Option<PathBuf>,
    /// The folder of references.
    #[arg(long, default_value = "references")]
    references: PathBuf,
    /// The folder of what is set by hand.
    #[arg(long, default_value = BY_HAND)]
    by_hand: PathBuf,
    /// The committed limits.
    #[arg(long, default_value = overlap::LIMITS_FILE)]
    limits: PathBuf,
    /// The review page's viewer, as `npm run viewer` writes it.
    #[arg(long, default_value = review::VIEWER_FILE)]
    viewer: PathBuf,
    /// A missing or empty folder to unpack the sources and build the parts in.
    #[arg(long)]
    work: PathBuf,
    /// The folder to write the archive, its `SHA256SUMS`, the run report and the review page into.
    #[arg(long)]
    out: PathBuf,
}

#[derive(Subcommand)]
enum ByHandCommand {
    /// Keep the SHA-256 of every LDraw file a part is made from now, once what is set by hand for it has
    /// been looked at, so a later build can tell when one changes.
    Record {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder of what is set by hand.
        #[arg(long, default_value = BY_HAND)]
        by_hand: PathBuf,
        /// A part whose files to keep, by name, such as 44568; repeat for more. Every part something is
        /// set by hand for when none is given.
        #[arg(long = "part")]
        parts: Vec<String>,
    },
}

#[derive(Subcommand)]
enum ReferencesCommand {
    /// Compare a build's shapes, connection points and grids with the references, and write what
    /// was found into the build's folder. Fails when a part differs from a reference that is not
    /// stale, or a placement does not come out as it should.
    Check {
        /// The folder the shapes, connections and grids commands wrote into.
        #[arg(long)]
        build: PathBuf,
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The unpacked Shadow Library: the folder holding its `parts` and `p`.
        #[arg(long)]
        shadow: PathBuf,
        /// The folder of references.
        #[arg(long, default_value = "references")]
        references: PathBuf,
    },
    /// Remake a part's references from what the converter makes of it now, once the owner has looked
    /// at the part.
    Remake {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The unpacked Shadow Library: the folder holding its `parts` and `p`.
        #[arg(long)]
        shadow: PathBuf,
        /// The folder of references.
        #[arg(long, default_value = "references")]
        references: PathBuf,
        /// The folder of what is set by hand.
        #[arg(long, default_value = BY_HAND)]
        by_hand: PathBuf,
        /// A part whose references to remake, by name, such as 3001; repeat for more.
        #[arg(long = "part", required = true)]
        parts: Vec<String>,
    },
}

#[derive(Subcommand)]
enum SourcesCommand {
    /// Print the next free sources release tag for a day.
    NextTag {
        /// The day, YYYY-MM-DD.
        #[arg(long)]
        date: String,
        /// A file listing the existing tags, one a line.
        #[arg(long)]
        tags: PathBuf,
    },
    /// Check a fresh download and write its pins, readme and SHA256SUMS.
    Pin {
        /// The folder holding the downloaded files.
        #[arg(long)]
        dir: PathBuf,
        /// The sources release tag the files will be kept under.
        #[arg(long)]
        release: String,
        /// The day of the download, YYYY-MM-DD.
        #[arg(long)]
        date: String,
        /// The Shadow Library's full commit.
        #[arg(long)]
        shadow_commit: String,
        /// The date of that commit, YYYY-MM-DD.
        #[arg(long)]
        shadow_date: String,
        /// The last LDraw update the Shadow Library covers, YYYY-RR.
        #[arg(long)]
        shadow_covers: String,
        /// The file naming the set models, one a line.
        #[arg(long)]
        models: PathBuf,
        /// Where to write the pins file.
        #[arg(long)]
        out_pins: PathBuf,
    },
    /// Check that a folder holds every pinned file with its pinned checksum.
    Verify {
        /// The pins file.
        #[arg(long)]
        pins: PathBuf,
        /// The folder holding the kept files.
        #[arg(long)]
        dir: PathBuf,
    },
    /// Unpack a zip archive into an empty folder, refusing unsafe entries.
    Unpack {
        /// The archive.
        #[arg(long)]
        archive: PathBuf,
        /// The folder to unpack into; missing or empty.
        #[arg(long)]
        dest: PathBuf,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Sources(command) => sources(command),
        Command::Shapes {
            ldraw,
            out,
            parts,
            renames,
        } => shapes(&ldraw, &out, &parts, renames.as_deref()),
        Command::Connections {
            ldraw,
            shadow,
            pins,
            by_hand,
            out,
            parts,
            renames,
        } => connections(&ldraw, &shadow, &pins, &by_hand, &out, &parts, renames.as_deref()),
        Command::Grids {
            ldraw,
            out,
            parts,
            renames,
        } => grids(&ldraw, &out, &parts, renames.as_deref()),
        Command::Joints { ldraw, by_hand, build } => {
            if joints(&ldraw, &by_hand, &build)?.by_hand.fails() {
                bail!("{WRONG_STOP}");
            }
            Ok(())
        }
        Command::Tables {
            ldraw,
            rebrickable,
            shapes,
            previous,
            out,
        } => tables(&ldraw, &rebrickable, &shapes, previous.as_deref(), &out),
        Command::Package {
            build,
            ldraw,
            shadow,
            pins,
            version,
            previous,
            out,
        } => {
            if !package(&build, &ldraw, &shadow, &pins, &version, previous.as_deref(), &out)?.is_empty() {
                bail!("{UNREACHED}");
            }
            Ok(())
        }
        Command::References(command) => references(command),
        Command::ByHand(command) => by_hand_files(command),
        Command::Overlap {
            build,
            models,
            pins,
            limits,
        } => {
            if overlap_check(&build, &models, &pins, &limits)?.fails() {
                bail!("{ABOVE_LIMIT}");
            }
            Ok(())
        }
        Command::Prints { build, ldraw } => {
            if prints_check(&build, &Library::open(&ldraw)?)?.fails() {
                bail!("{NOT_TURNED}");
            }
            Ok(())
        }
        Command::Build(args) => build_release(&args),
    }
}

/// The committed folder of what is set by hand.
const BY_HAND: &str = "by-hand";
/// Why the build fails when the overlap check does (RUN-2).
const ABOVE_LIMIT: &str = "the share of checked pairs that share a cube is above the committed limit";
/// Why the build fails when the reference checks do (RUN-2).
const DIFFERS: &str = "a part differs from its reference, or a placement is wrong";
/// Why the build fails when the lookup's check does (CHK-10, CHK-11).
const UNREACHED: &str = "the lookup lacks a name, leads a name nowhere, or does not agree with the index";
/// The name that must end at an exact shape, its own or a rename's: a very common old part that led
/// nowhere before obsolete parts were converted (CHK-12).
const MUST_DRAW: &str = "3660";
/// Why the build fails when it does not.
const NOT_DRAWN: &str = "3660 does not end at an exact shape";
/// Why the build fails when a joint whose stops are known comes out wrong (VER-1, VER-7).
const WRONG_STOP: &str = "a pair whose stops are known does not stop there";
/// Why the build fails when a listed print is no longer turned from its plain part (TRN-4).
const NOT_TURNED: &str = "a print listed as turned from its plain part no longer is";

fn build_release(args: &BuildArgs) -> Result<()> {
    let started = Instant::now();
    let pins = pins::read_pins(&args.pins)?;
    pins.verify(&args.sources)?;
    let previous_index = args.previous.as_ref().map(|folder| folder.join(index::INDEX_FILE));
    let previous = previous_index.as_deref().map(index::read_previous).transpose()?;
    let version = index::release_version(&args.version, &pins, previous.as_ref())?;
    let before = match (&args.previous_assets, &previous) {
        (Some(assets), Some(previous)) => run_report::before(assets, &previous.version)?,
        _ => Before::default(),
    };
    let viewer = read(&args.viewer).context("the review page's viewer is made by `npm run viewer`")?;
    if args.work.exists() && fs::read_dir(&args.work)?.next().is_some() {
        bail!("{} is not empty", args.work.display());
    }
    let library = args.work.join("library");
    archive::unpack_zip(&args.sources.join(pins::LDRAW_FILE), &library, Limits::SOURCES)?;
    let shadow_folder = args.work.join("shadow");
    archive::unpack_zip(&args.sources.join(pins::SHADOW_FILE), &shadow_folder, Limits::SOURCES)?;
    let (ldraw, shadow) = (library.join("ldraw"), archive::only_folder(&shadow_folder)?);
    let build = args.work.join("build");
    let files = Library::open(&ldraw)?;
    let previous_renames = args.previous.as_ref().map(|folder| folder.join(renames::RENAMES_FILE));
    let table = renames_table(&files, previous_renames.as_deref(), &build)?;
    let renames_file = build.join(renames::RENAMES_FILE);
    shapes(&ldraw, &build, &[], Some(&renames_file))?;
    connections(
        &ldraw,
        &shadow,
        &args.pins,
        &args.by_hand,
        &build,
        &[],
        Some(&renames_file),
    )?;
    grids(&ldraw, &build, &[], Some(&renames_file))?;
    let joints = joints(&ldraw, &args.by_hand, &build)?;
    let (ends, offered) = names_table(&files, &table.renames, &build.join(convert::LIST_FILE), &build)?;
    catalog_table(&args.sources, &table, &ends, &offered, &build)?;
    let references = references_check(&build, &ldraw, &shadow, &args.references)?;
    let overlap = overlap_check(&build, &args.sources, &args.pins, &args.limits)?;
    let prints = prints_check(&build, &files)?;
    check_fits(&build, &files)?;
    let unreached = package(
        &build,
        &ldraw,
        &shadow,
        &args.pins,
        &args.version,
        previous_index.as_deref(),
        &args.out,
    )?;
    let archive = args.out.join(release::file_name(version));
    let report = write_report(args, &build, previous.as_ref(), Run::measure(started), &archive, before)?;
    let sampled = sample::pick(&report.version, &Candidates::gather(&build, &report)?);
    let mut drawn = joints_check::sample(&build, &report.version)?;
    drawn.extend(fits_check::sample(&build)?);
    let page = review::write(&build, &report.version, &sampled, &drawn, &viewer, &args.out)?;
    println!(
        "{}: built in {:.0} s on {} threads, at most {}; the run report is {}",
        report.version,
        report.run.seconds,
        report.run.threads,
        report.run.peak_memory_bytes.map_or_else(
            || "an unknown amount of memory".to_owned(),
            |bytes| format!("{} MB", bytes / 1_000_000)
        ),
        args.out.join(run_report::REPORT_FILE).display()
    );
    let lookup = report.growth.lookup;
    println!(
        "{}: {} bytes, {} with gzip, {} with brotli",
        lookup::LOOKUP_FILE,
        lookup.raw,
        lookup.gzip,
        lookup.brotli
    );
    println!(
        "{} parts and {} joints to review in {}",
        sampled.len(),
        drawn.len(),
        page.display()
    );
    let failures: Vec<&str> = [
        (references.fails(), DIFFERS),
        (overlap.fails(), ABOVE_LIMIT),
        (!unreached.is_empty(), UNREACHED),
        (
            !matches!(ends.get(MUST_DRAW), Some(End::Exact | End::Renamed(_))),
            NOT_DRAWN,
        ),
        (joints.by_hand.fails(), WRONG_STOP),
        (prints.fails(), NOT_TURNED),
    ]
    .into_iter()
    .filter_map(|(fails, why)| fails.then_some(why))
    .collect();
    if !failures.is_empty() {
        bail!("the build fails: {}", failures.join("; "));
    }
    Ok(())
}

/// Writes the run report of the build in `build`, whose archive is at `archive`, beside the archive, with
/// the parts whose other points changed since the release before when the build was given one (RUN-3,
/// TCK-4).
fn write_report(
    args: &BuildArgs,
    build: &Path,
    previous: Option<&index::Previous>,
    run: Run,
    archive: &Path,
    before: Before,
) -> Result<run_report::RunReport> {
    let mut report = run_report::build(build, previous, run, archive, before)?;
    if let Some(folder) = &args.previous {
        report.tubes.other_points = Some(run_report::other_points(build, folder)?);
    }
    run_report::write(&report, &args.out)?;
    Ok(report)
}

fn overlap_check(build: &Path, models: &Path, pins_file: &Path, limits: &Path) -> Result<overlap::Report> {
    let names: Vec<String> = pins::read_pins(pins_file)?
        .models
        .files
        .into_iter()
        .map(|file| file.name)
        .collect();
    let report = overlap::check(build, models, &names, overlap::read_limits(limits)?)?;
    overlap::write(&report, build)?;
    for model in &report.models {
        if let Some(problem) = &model.problem {
            eprintln!("{}: not checked: {problem}", model.name);
        }
    }
    let skipped = |counts: &BTreeMap<String, u64>| counts.values().sum::<u64>();
    println!(
        "{} models: {} of {} pairs checked share a cube, {:.2}%; {} pairs and {} parts skipped; {}",
        report.models.len(),
        report.overlapping_pairs(),
        report.checked,
        report.percent,
        skipped(&report.skipped_pairs),
        skipped(&report.skipped_parts),
        report
            .limit
            .map_or_else(|| "no limit yet".to_owned(), |limit| format!("limit {limit}%"))
    );
    for (why, count) in &report.no_shape {
        println!("no shape, {why}: {} names, placed {} times", count.names, count.placed);
    }
    Ok(report)
}

/// Checks where the fit points of the build in `build` put tires and glass against the assemblies of
/// `library`, and writes what it found there (CHE-1, CHE-2).
fn check_fits(build: &Path, library: &Library) -> Result<()> {
    let report = fits_check::check(build, library)?;
    fits_check::write(&report, build)?;
    for found in &report.out_of_place {
        let ([first, second], [x, y, z], [px, py, pz]) = (&found.parts, found.is_at, found.put_at);
        eprintln!(
            "{}: has {second} at {x} {y} {z}, where the point of {first} puts it at {px} {py} {pz}, turned by {:.1} \
             degrees",
            found.assembly, found.turned
        );
    }
    for alone in &report.alone {
        eprintln!("{}: no part joins its point of the group {}", alone.part, alone.group);
    }
    for found in &report.other_groups {
        let ([first, second], [one, other]) = (&found.parts, &found.groups);
        eprintln!(
            "{}: has {second}, of the group {other}, on {first}, of the group {one}",
            found.assembly
        );
    }
    for part in report.unlisted.keys() {
        eprintln!("{part}: the Shadow Library's own point is used, but its group is not a library group");
    }
    println!(
        "{} fit points placed by hand; {} pairs; {} assemblies checked, {} out of place; {} points filled",
        report.placed.values().sum::<usize>(),
        report.pairs,
        report.checked,
        report.out_of_place.len(),
        report.filled
    );
    Ok(())
}

/// Compares the prints of `library` with their plain parts, by the build in `build`, and writes what it
/// found there (CHK-13, TRN-4 to TRN-7).
fn prints_check(build: &Path, library: &Library) -> Result<prints::Report> {
    let report = prints::check(build, library)?;
    prints::write(&report, build)?;
    for outlier in &report.outliers {
        eprintln!(
            "{}: reaches {:.1} LDU beyond its plain part, {}{}",
            outlier.print,
            outlier.beyond,
            outlier.plain,
            if outlier.apart { ", and lies apart from it" } else { "" }
        );
    }
    for (print, problem) in &report.unresolved {
        eprintln!("{print}: not compared with its plain part: {problem}");
    }
    for turn in &report.turns {
        eprintln!(
            "{}: {:.1}% of the corners of its plain part, {}, match as turned, and {:.1}% without the turn: {}",
            turn.print,
            turn.turned,
            turn.plain,
            turn.unturned,
            if turn.wrong {
                "correct or remove its entry in src/tables/names.rs"
            } else {
                "its turn is in doubt"
            }
        );
    }
    for (print, why) in &report.unused_turns {
        eprintln!("{print}: its turn in src/tables/names.rs is not used: {why}");
    }
    println!(
        "{} prints compared with their plain parts; {} do not sit on theirs",
        report.compared,
        report.outliers.len()
    );
    Ok(report)
}

fn by_hand_files(command: ByHandCommand) -> Result<()> {
    match command {
        ByHandCommand::Record { ldraw, by_hand, parts } => {
            let parts = if parts.is_empty() {
                by_hand::parts(&by_hand)?.into_iter().collect()
            } else {
                parts
            };
            by_hand::record(&Library::open(&ldraw)?, &by_hand, &parts)?;
            println!("kept the files of {} parts", parts.len());
        }
    }
    Ok(())
}

fn references(command: ReferencesCommand) -> Result<()> {
    match command {
        ReferencesCommand::Check {
            build,
            ldraw,
            shadow,
            references,
        } => {
            if references_check(&build, &ldraw, &shadow, &references)?.fails() {
                bail!("{DIFFERS}");
            }
        }
        ReferencesCommand::Remake {
            ldraw,
            shadow,
            references,
            by_hand,
            parts,
        } => {
            let (library, shadow) = (Library::open(&ldraw)?, Library::open(&shadow)?);
            for part in &parts {
                let remade = references_check::remake(&library, &shadow, &by_hand, &references, part)?;
                println!("{part}: remade its {}", remade.join(" and "));
            }
        }
    }
    Ok(())
}

fn references_check(build: &Path, ldraw: &Path, shadow: &Path, references: &Path) -> Result<references_check::Report> {
    let report = references_check::check(build, &Library::open(ldraw)?, &Library::open(shadow)?, references)?;
    references_check::write(&report, build)?;
    for (kind, outcome) in report
        .shapes
        .iter()
        .map(|outcome| ("shape", outcome))
        .chain(report.points.iter().map(|outcome| ("connection points", outcome)))
    {
        if !outcome.stale.is_empty() {
            eprintln!(
                "{}: {kind} reference stale, made from files changed since: {}",
                outcome.part,
                outcome.stale.join(", ")
            );
        }
        if let Some(problem) = &outcome.problem {
            eprintln!("{}: {kind}: {problem}", outcome.part);
        }
    }
    for pair in &report.placements {
        if let Some(problem) = &pair.problem {
            eprintln!("{}: {problem}", pair.name);
        }
    }
    let (python, shapes) = report.made_by_python();
    println!(
        "{shapes} shapes, {} connection points and {} placements compared; {} stale; \
         {python} of {shapes} shape references made by the spikes' Python converter",
        report.points.len(),
        report.placements.len(),
        report.stale_parts().len()
    );
    Ok(report)
}

/// Packages the build in `build` and returns each problem the lookup's check found (CHK-10, CHK-11),
/// once the archive is written.
fn package(
    build: &Path,
    ldraw: &Path,
    shadow: &Path,
    pins_file: &Path,
    version: &str,
    previous_index: Option<&Path>,
    out: &Path,
) -> Result<Vec<String>> {
    let pins = pins::read_pins(pins_file)?;
    let previous = previous_index.map(index::read_previous).transpose()?;
    let version = index::release_version(version, &pins, previous.as_ref())?;
    let index = index::build(build, version, &pins, results::read(build)?)?;
    let renames = renames::read(&build.join(renames::RENAMES_FILE))?;
    let dropped = changes::read_dropped(&build.join(renames::REPORT_FILE))?;
    let library = Library::open(ldraw)?;
    let authors = credits::authors(&index, &library, &renames, ldraw)?;
    let lookup = lookup::build(&names::read(&build.join(names::NAMES_FILE))?, &index, version);
    let unreached = lookup::check(&lookup, &lookup::names(&library, &renames), &index);
    index::write(&index, build)?;
    lookup::write(&lookup, build)?;
    let search = search::build(&index, &lookup, &catalog::read(&build.join(catalog::CATALOG_FILE))?);
    search::write(&search, build)?;
    let redrawn = match (previous_index.and_then(Path::parent), &previous) {
        (Some(folder), Some(previous)) => drawn::compare(
            &drawn::read(folder, previous.format_version)?,
            &drawn::read(build, index::FORMAT_VERSION)?,
        ),
        _ => Vec::new(),
    };
    drawn::write(&redrawn, build)?;
    let joints = joints_convert::read_list(build)?;
    let before = previous_index
        .and_then(Path::parent)
        .map(package_joints::read)
        .transpose()?;
    let difference = before
        .flatten()
        .map(|before| package_joints::compare(&before, &joints.hinges, &joints.balls));
    let mut changes = changes::compare(previous.as_ref(), &index, &renames, &dropped, redrawn.len());
    changes.joints = difference.as_ref().map(|difference| difference.counts);
    package_joints::write(&package_joints::build(&joints.hinges, &joints.balls, version), build)?;
    package_joints::write_moved(difference.map(|difference| difference.moved).as_ref(), build)?;
    colors::write(&colors::read(ldraw)?, build)?;
    changes::write(&changes, build)?;
    credits::write_licenses(ldraw, shadow, build)?;
    credits::write(build, version, &pins, &authors, &fits::read(build)?)?;
    let archive = release::write(build, version, &index, out)?;
    match &changes.previous {
        Some(before) => println!(
            "{} parts; since {before}: {} added, {} removed, {} renamed, {} changed, {} renames dropped, \
             {} catalog part numbers drawn as another part",
            index.parts.len(),
            changes.added.len(),
            changes.removed.len(),
            changes.renamed.len(),
            changes.changed.len(),
            changes.dropped_renames.len(),
            redrawn.len()
        ),
        None => println!("{} parts; the first release", index.parts.len()),
    }
    println!("{} names in {}", lookup.names.len(), lookup::LOOKUP_FILE);
    println!(
        "{} parts, {} numbers and {} numbers without their print in {}",
        search.parts.len(),
        search.numbers.len(),
        search.numbers_without_print(),
        search::SEARCH_FILE
    );
    match changes.joints {
        Some(counts) => println!(
            "{} hinge joints and {} ball joints: {} added, {} removed, {} changed",
            joints.hinges.len(),
            joints.balls.len(),
            counts.added,
            counts.removed,
            counts.changed
        ),
        None => println!(
            "{} hinge joints and {} ball joints; no release before to compare them with",
            joints.hinges.len(),
            joints.balls.len()
        ),
    }
    println!(
        "{}: {} files, SHA-256 {}",
        archive.path.display(),
        archive.files,
        archive.sha256
    );
    for problem in &unreached {
        eprintln!("{problem}");
    }
    Ok(unreached)
}

fn tables(ldraw: &Path, rebrickable: &Path, shapes: &Path, previous: Option<&Path>, out: &Path) -> Result<()> {
    let library = Library::open(ldraw)?;
    let table = renames_table(&library, previous, out)?;
    let (ends, offered) = names_table(&library, &table.renames, shapes, out)?;
    catalog_table(rebrickable, &table, &ends, &offered, out)
}

/// Writes into `out` the renames table of `library`, with the renames of the previous release's table
/// at `previous` carried forward, and what it left out and dropped (TBL-4, TBL-5), and says which
/// corrections of LDraw's wrong redirects are not used (RDR-4).
fn renames_table(library: &Library, previous: Option<&Path>, out: &Path) -> Result<Renames> {
    let previous = previous.map(renames::read).transpose()?.unwrap_or_default();
    let table = renames::build(library, &previous)?;
    fs::create_dir_all(out).with_context(|| format!("creating {}", out.display()))?;
    renames::write(&table.renames, out)?;
    renames::write_report(&table, out)?;
    for left in &table.left_out {
        eprintln!("{}: left out of the renames: {}", left.name, left.reason);
    }
    for dropped in &table.dropped {
        eprintln!("{}: rename dropped: {} is gone", dropped.name, dropped.to);
    }
    for (name, why) in &table.unused_corrections {
        eprintln!("{name}: its correction is not used: {why}");
    }
    Ok(table)
}

/// Writes into `out` the catalog table, from Rebrickable's files in `rebrickable`, where every name
/// ends, `ends`, and the parts a parts picker offers, `offered` (TBL-1, TBL-3, PTP-3), and counts what
/// it reached beside the renames `table`'s.
fn catalog_table(
    rebrickable: &Path,
    table: &Renames,
    ends: &BTreeMap<String, End>,
    offered: &BTreeSet<String>,
    out: &Path,
) -> Result<()> {
    let catalog = catalog::build(&catalog::CatalogFiles::read(rebrickable)?, ends, offered);
    catalog::write(&catalog, out)?;
    let coverage = results::coverage(out)?;
    println!(
        "{} renames, {} left out, {} dropped; {} of {} catalog part numbers reach a shape",
        table.renames.len(),
        table.left_out.len(),
        table.dropped.len(),
        coverage.reached,
        coverage.parts
    );
    Ok(())
}

/// Writes into `out` where every name of `library` and the renames `renames` ends, once the shapes
/// list at `shapes` says which parts have a shape (NAM-1, NAM-2). Returns those ends, and the names of
/// the converted parts a parts picker offers (KND-4).
fn names_table(
    library: &Library,
    renames: &[Rename],
    shapes: &Path,
    out: &Path,
) -> Result<(BTreeMap<String, End>, BTreeSet<String>)> {
    let names = names::work_out(library, renames)?;
    let ends = names.after_shapes(&catalog::published(shapes)?);
    names::write(&ends, out)?;
    let counts = names::count(&ends);
    println!(
        "{} names: {} exact, {} renamed, {} stand-in, {} no shape",
        ends.len(),
        counts.exact,
        counts.renamed,
        counts.stand_in,
        counts.no_shape
    );
    Ok((ends, names.offered()))
}

/// The files to convert: those `names` names, or every file selected for conversion, with the renames
/// table at `renames`, or one worked out from `library` alone when none is given (NAM-2a).
fn selected(library: &Library, names: &[String], renames: Option<&Path>) -> Result<Vec<Selected>> {
    let renames = match renames {
        Some(path) => renames::read(path)?,
        None => renames::build(library, &[])?.renames,
    };
    convert::keys_for(library, names, &renames)
}

fn grids(ldraw: &Path, out: &Path, names: &[String], renames: Option<&Path>) -> Result<()> {
    let library = Library::open(ldraw)?;
    let keys: Vec<String> = selected(&library, names, renames)?
        .into_iter()
        .map(|part| part.key)
        .collect();
    let parts = grids_convert::convert(&library, &keys, out)?;
    grids_convert::write_list(&parts, out)?;
    let (mut written, mut suspect, mut missing) = (0, 0, 0);
    for part in &parts {
        match (&part.grid, &part.missing) {
            (Some(grid), _) => {
                written += 1;
                suspect += usize::from(grid.suspect);
            }
            (None, reason) => {
                missing += 1;
                eprintln!("{}: no grid: {}", part.name, reason.as_deref().unwrap_or_default());
            }
        }
    }
    println!("{written} grids written, {suspect} of them suspect; {missing} parts without a grid");
    Ok(())
}

/// Works out the joints of the build in `build`, checks and corrects them by what is set by hand in
/// `by_hand`, and lists them there (STP-1, FIX-1, VER-1).
fn joints(ldraw: &Path, by_hand: &Path, build: &Path) -> Result<joints_convert::Joints> {
    let started = Instant::now();
    let library = Library::open(ldraw)?;
    let set = stops_by_hand::read(by_hand)?;
    let mut hinges = joints_convert::work_out(&library, build)?;
    let points = tilts::balls(build)?;
    let mut balls = tilts::work_out(&library, build, &points)?;
    let sources = by_hand::read_sources(by_hand)?;
    let report = stops_by_hand::settle(&set, &sources, &library, &mut hinges, &mut balls, &points)?;
    let joints = joints_convert::Joints {
        hinges,
        balls,
        by_hand: report,
        seconds: started.elapsed().as_secs_f64(),
    };
    joints_convert::write_list(&joints, build)?;
    for check in &joints.by_hand.checks {
        let [first, second] = &check.parts;
        if !check.stale.is_empty() {
            eprintln!(
                "{first} with {second}: known stops stale: files changed since: {}",
                check.stale.join(", ")
            );
        }
        if let Some(problem) = &check.problem {
            let way = check.way.map_or_else(String::new, |way| format!(", {}", way.name()));
            eprintln!("{first} with {second}{way}: {problem}");
        }
    }
    for (what, entries) in [("stale", &joints.by_hand.stale), ("lost", &joints.by_hand.lost)] {
        for (joint, files) in entries {
            eprintln!(
                "{joint}: corrected by hand, {what}: files changed since: {}",
                files.join(", ")
            );
        }
    }
    let (hinges, balls) = (joints_convert::count(&joints.hinges), tilts::count(&joints.balls));
    let kinds = |counts: &joints_convert::Counts| {
        let kinds: Vec<String> = counts
            .ways
            .iter()
            .map(|(kind, count)| format!("{count} {kind}"))
            .collect();
        kinds.join(", ")
    };
    println!(
        "{} hinge joints, by way: {}; {} ball joints: {}; {} corrected by hand; worked out in {:.0} s",
        hinges.joints,
        kinds(&hinges),
        balls.joints,
        kinds(&balls),
        joints.by_hand.corrected.len(),
        joints.seconds
    );
    Ok(joints)
}

fn connections(
    ldraw: &Path,
    shadow: &Path,
    pins_file: &Path,
    by_hand: &Path,
    out: &Path,
    names: &[String],
    renames: Option<&Path>,
) -> Result<()> {
    let covers_name = pins::read_pins(pins_file)?.shadow.covers;
    let covers = pins::parse_update_name(&covers_name)
        .with_context(|| format!("the pins file's Shadow Library covers `{covers_name}`, not YYYY-RR"))?;
    let library = Library::open(ldraw)?;
    let shadow = Library::open(shadow)?;
    let keys: Vec<String> = selected(&library, names, renames)?
        .into_iter()
        .map(|part| part.key)
        .collect();
    let converted: BTreeSet<String> = if names.is_empty() {
        keys.iter().cloned().collect()
    } else {
        selected(&library, &[], renames)?
            .into_iter()
            .map(|part| part.key)
            .collect()
    };
    let points = by_hand::read_points(by_hand)?;
    let settled = by_hand::settle(&points, &by_hand::read_sources(by_hand)?, &library, &shadow, &converted)?;
    print_by_hand(&settled.report);
    let known = fits::gather(&points, &settled, &library, &shadow, &converted);
    let set = ByHand {
        outs: &stops_by_hand::read(by_hand)?.outs,
        library_groups: &points.library_groups,
    };
    let converted = connections_convert::convert(&library, &shadow, settled.points, set, &keys, covers, out)?;
    connections_convert::write_list(&converted, &settled.report, &known, out)?;
    let (mut with, mut without, mut off, mut updated) = (0, 0, 0, 0);
    for part in &converted.parts {
        match (&part.connections, &part.missing) {
            (Some(connections), _) => {
                with += 1;
                off += usize::from(!connections.off_part.is_empty());
                updated += usize::from(connections.updated_after_shadow.is_some());
            }
            (None, Some(reason)) if reason == NO_POINTS => without += 1,
            (None, reason) => {
                without += 1;
                eprintln!(
                    "{}: no connection points: {}",
                    part.name,
                    reason.as_deref().unwrap_or_default()
                );
            }
        }
    }
    println!(
        "{with} parts with connection points, {without} without; {off} with points off the part, \
         {updated} updated after the Shadow Library"
    );
    print_tubes(&converted);
    Ok(())
}

/// Says how many tube points were written, which placed by hand were left out (HND-1), and what the rules
/// for tubes do not cover (TUB-5).
fn print_tubes(converted: &connections_convert::Converted) {
    let (mut points, mut parts) = (0, 0);
    for part in &converted.parts {
        let Some(tubes) = &part.tubes else { continue };
        for [x, y, z] in &tubes.repeats_by_hand {
            eprintln!(
                "{}: the tube point placed by hand at {x} {y} {z} is left out: it repeats a tube point the part \
                 already has, so its entry can be removed",
                part.name
            );
        }
        points += tubes.points;
        parts += usize::from(tubes.points > 0);
    }
    let finds = &converted.finds;
    for name in &finds.new_files {
        eprintln!(
            "{name}: a file of p/ described as a stud tube that is on neither list of the converter's: no part \
             gets a tube point from it"
        );
    }
    for name in &finds.with_shadow_points {
        eprintln!(
            "{name}: the Shadow Library has come to give this tube file a point of its own: a part that uses it \
             gets that point and the tube point"
        );
    }
    for (part, copies) in &finds.coarse {
        eprintln!(
            "{part}: reaches {}, a tube file drawn coarser or finer, which gives no tube point",
            copies.join(", ")
        );
    }
    println!("{points} tube points on {parts} parts");
}

/// Says what became of the points placed by hand (PNT-4).
fn print_by_hand(report: &by_hand::Report) {
    for (part, files) in &report.stale {
        eprintln!(
            "{part}: points placed by hand, stale: files changed since: {}",
            files.join(", ")
        );
    }
    for (part, files) in &report.lost {
        eprintln!(
            "{part}: points placed by hand, lost: not converted, and files changed since: {}",
            files.join(", ")
        );
    }
    for part in report.unneeded.keys() {
        eprintln!("{part}: points placed by hand, no longer needed: the Shadow Library gives it its own");
    }
    println!(
        "{} parts given points by hand: {} stale; {} lost and {} no longer needed",
        report.given.len(),
        report.stale.len(),
        report.lost.len(),
        report.unneeded.len()
    );
}

fn shapes(ldraw: &Path, out: &Path, names: &[String], renames: Option<&Path>) -> Result<()> {
    let library = Library::open(ldraw)?;
    let parts = convert::convert(&library, &selected(&library, names, renames)?, out)?;
    convert::write_list(&parts, out)?;
    let mut missing = 0;
    for part in &parts {
        if let Some(reason) = &part.missing {
            missing += 1;
            eprintln!("{}: no shape: {reason}", part.name);
        }
    }
    println!(
        "{} shapes written, {missing} parts without a shape",
        parts.len() - missing
    );
    Ok(())
}

fn sources(command: SourcesCommand) -> Result<()> {
    match command {
        SourcesCommand::NextTag { date, tags } => {
            let text = read(&tags)?;
            let existing: Vec<String> = text.lines().map(str::to_owned).collect();
            println!("{}", pins::next_sources_tag(&date, &existing)?);
        }
        SourcesCommand::Pin {
            dir,
            release,
            date,
            shadow_commit,
            shadow_date,
            shadow_covers,
            models,
            out_pins,
        } => {
            let models = pins::read_models(&read(&models)?);
            let inputs = PinInputs {
                release,
                date,
                shadow_commit,
                shadow_date,
                shadow_covers,
                models,
            };
            let pinned = pins::pin(&dir, &inputs)?;
            for name in &pinned.dropped_models {
                eprintln!("left out {name}: its header names no CC BY license");
            }
            pins::write_pinned(&pinned.pins, &dir, &out_pins)?;
        }
        SourcesCommand::Verify { pins, dir } => {
            pins::read_pins(&pins)?.verify(&dir)?;
            println!("every pinned file matches");
        }
        SourcesCommand::Unpack { archive, dest } => {
            let files = archive::unpack_zip(&archive, &dest, Limits::SOURCES)?;
            println!("unpacked {} files", files.len());
        }
    }
    Ok(())
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}
