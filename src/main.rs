//! The command-line program: one command for every step, run the same way locally and in the
//! workflows (RUN-1).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use brick_part_data::checks::report::{self as run_report, Run};
use brick_part_data::checks::sample::{self, Candidates};
use brick_part_data::checks::{overlap, results, review};
use brick_part_data::connections::convert::{self as connections_convert, NO_POINTS};
use brick_part_data::grids::convert as grids_convert;
use brick_part_data::ldraw::library::Library;
use brick_part_data::package::version::{self, Version};
use brick_part_data::package::{archive as release, changes, colors, credits, index};
use brick_part_data::references::check as references_check;
use brick_part_data::shapes::convert;
use brick_part_data::sources::archive::{self, Limits};
use brick_part_data::sources::pins::{self, PinInputs, Pins};
use brick_part_data::tables::{catalog, renames};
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
    /// Convert plain parts and plain assemblies into checked GLB shapes, and list them.
    Shapes {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder to write the shapes and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part to convert, by name, such as 3001; repeat for more. Every plain part and assembly
        /// when none is given.
        #[arg(long = "part")]
        parts: Vec<String>,
    },
    /// Gather each plain part's and assembly's connection points from the Shadow Library, check them
    /// against its shape, and list them.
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
        /// The folder to write the connection points and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part, by name, such as 3001; repeat for more. Every plain part and assembly when none is
        /// given.
        #[arg(long = "part")]
        parts: Vec<String>,
    },
    /// Fill each plain part's and assembly's shape into a solid grid of 1 LDU cubes, and list them.
    Grids {
        /// The unpacked LDraw library: the folder holding `parts` and `p`.
        #[arg(long)]
        ldraw: PathBuf,
        /// The folder to write the grids and their list into.
        #[arg(long)]
        out: PathBuf,
        /// A part, by name, such as 3001; repeat for more. Every plain part and assembly when none is
        /// given.
        #[arg(long = "part")]
        parts: Vec<String>,
    },
    /// Write the renames table and the catalog table, from the LDraw library and Rebrickable's files.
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
    /// Package a build as a release: write its index, color table, change list, credits, readme and
    /// license texts into the build's folder, then the archive and its `SHA256SUMS`.
    Package {
        /// The folder the shapes, connections, grids and tables commands wrote into.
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
        /// The index of the release before this one; none for the first release.
        #[arg(long)]
        previous: Option<PathBuf>,
        /// The folder to write the archive and its `SHA256SUMS` into.
        #[arg(long)]
        out: PathBuf,
    },
    /// Compare a build with the committed references, or remake a reference.
    #[command(subcommand)]
    References(ReferencesCommand),
    /// Check the solid grids on the set models, and write what was found into the build's folder.
    /// Fails when a limit is committed and the share of checked pairs that share a cube is above it.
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
    /// Build a release from the kept sources: check them against their pins, unpack them, run every
    /// step and check, package the release, and write the run report and the review page beside it.
    /// Fails, once all is written, when a part differs from a reference that is not stale, a
    /// placement is wrong, or the share of overlapping pairs is above the committed limit.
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
    /// The unpacked archive of the release before this one: the folder holding its index and renames
    /// table. None for the first release.
    #[arg(long)]
    previous: Option<PathBuf>,
    /// The folder of references.
    #[arg(long, default_value = "references")]
    references: PathBuf,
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
        Command::Shapes { ldraw, out, parts } => shapes(&ldraw, &out, &parts),
        Command::Connections {
            ldraw,
            shadow,
            pins,
            out,
            parts,
        } => connections(&ldraw, &shadow, &pins, &out, &parts),
        Command::Grids { ldraw, out, parts } => grids(&ldraw, &out, &parts),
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
        } => package(&build, &ldraw, &shadow, &pins, &version, previous.as_deref(), &out),
        Command::References(command) => references(command),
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
        Command::Build(args) => build_release(&args),
    }
}

/// Why the build fails when the overlap check does (RUN-2).
const ABOVE_LIMIT: &str = "the share of checked pairs that share a cube is above the committed limit";
/// Why the build fails when the reference checks do (RUN-2).
const DIFFERS: &str = "a part differs from its reference, or a placement is wrong";

fn build_release(args: &BuildArgs) -> Result<()> {
    let started = Instant::now();
    let pins = pins::read_pins(&args.pins)?;
    pins.verify(&args.sources)?;
    let previous_index = args.previous.as_ref().map(|folder| folder.join(index::INDEX_FILE));
    let previous = previous_index.as_deref().map(index::read_previous).transpose()?;
    release_version(&args.version, &pins, previous.as_ref())?;
    let viewer = read(&args.viewer).context("the review page's viewer is made by `npm run viewer`")?;
    if args.work.exists() && fs::read_dir(&args.work)?.next().is_some() {
        bail!("{} is not empty", args.work.display());
    }
    let library = args.work.join("library");
    archive::unpack_zip(&args.sources.join(pins::LDRAW_FILE), &library, Limits::SOURCES)?;
    let shadow_folder = args.work.join("shadow");
    archive::unpack_zip(&args.sources.join(pins::SHADOW_FILE), &shadow_folder, Limits::SOURCES)?;
    let (ldraw, shadow) = (library.join("ldraw"), only_folder(&shadow_folder)?);
    let build = args.work.join("build");
    shapes(&ldraw, &build, &[])?;
    connections(&ldraw, &shadow, &args.pins, &build, &[])?;
    grids(&ldraw, &build, &[])?;
    let previous_renames = args.previous.as_ref().map(|folder| folder.join(renames::RENAMES_FILE));
    let shape_list = build.join(convert::LIST_FILE);
    tables(&ldraw, &args.sources, &shape_list, previous_renames.as_deref(), &build)?;
    let references = references_check(&build, &ldraw, &shadow, &args.references)?;
    let overlap = overlap_check(&build, &args.sources, &args.pins, &args.limits)?;
    package(
        &build,
        &ldraw,
        &shadow,
        &args.pins,
        &args.version,
        previous_index.as_deref(),
        &args.out,
    )?;
    let report = run_report::build(&build, previous.as_ref(), Run::measure(started))?;
    run_report::write(&report, &args.out)?;
    let sampled = sample::pick(&report.version, &Candidates::gather(&build, &report)?);
    let page = review::write(&build, &report.version, &sampled, &viewer, &args.out)?;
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
    println!("{} parts to review in {}", sampled.len(), page.display());
    let failures: Vec<&str> = [(references.fails(), DIFFERS), (overlap.fails(), ABOVE_LIMIT)]
        .into_iter()
        .filter_map(|(fails, why)| fails.then_some(why))
        .collect();
    if !failures.is_empty() {
        bail!("the build fails: {}", failures.join("; "));
    }
    Ok(())
}

/// The one folder an archive unpacked into `dir`, as GitHub's archive of a commit holds its files.
fn only_folder(dir: &Path) -> Result<PathBuf> {
    let entries: Vec<fs::DirEntry> = fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .collect::<std::io::Result<_>>()?;
    match entries.as_slice() {
        [entry] if entry.file_type()?.is_dir() => Ok(entry.path()),
        _ => bail!("{} does not hold exactly one folder", dir.display()),
    }
}

/// The release version, checked to follow the release before, whose index is `previous` (PKG-3).
fn release_version(version: &str, pins: &Pins, previous: Option<&index::Previous>) -> Result<Version> {
    let version = Version::parse(version)?;
    let before = match previous {
        Some(previous) => Some(version::Previous {
            version: Version::parse(&previous.version)?,
            sources_changed: previous.sources_differ(pins)?,
        }),
        None => None,
    };
    version::check(version, index::FORMAT_VERSION, before)?;
    Ok(version)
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
    Ok(report)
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
            parts,
        } => {
            let (library, shadow) = (Library::open(&ldraw)?, Library::open(&shadow)?);
            for part in &parts {
                let remade = references_check::remake(&library, &shadow, &references, part)?;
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

fn package(
    build: &Path,
    ldraw: &Path,
    shadow: &Path,
    pins_file: &Path,
    version: &str,
    previous: Option<&Path>,
    out: &Path,
) -> Result<()> {
    let pins = pins::read_pins(pins_file)?;
    let previous = previous.map(index::read_previous).transpose()?;
    let version = release_version(version, &pins, previous.as_ref())?;
    let index = index::build(build, version, &pins, results::read(build)?)?;
    let renames = renames::read(&build.join(renames::RENAMES_FILE))?;
    let dropped = changes::read_dropped(&build.join(renames::REPORT_FILE))?;
    let changes = changes::compare(previous.as_ref(), &index, &renames, &dropped);
    let authors = credits::authors(&index, &Library::open(ldraw)?, &renames, ldraw)?;
    index::write(&index, build)?;
    colors::write(&colors::read(ldraw)?, build)?;
    changes::write(&changes, build)?;
    credits::write_licenses(ldraw, shadow, build)?;
    credits::write(build, version, &pins, &authors)?;
    let archive = release::write(build, version, &index, out)?;
    match &changes.previous {
        Some(before) => println!(
            "{} parts; since {before}: {} added, {} removed, {} renamed, {} changed, {} renames dropped",
            index.parts.len(),
            changes.added.len(),
            changes.removed.len(),
            changes.renamed.len(),
            changes.changed.len(),
            changes.dropped_renames.len()
        ),
        None => println!("{} parts; the first release", index.parts.len()),
    }
    println!(
        "{}: {} files, SHA-256 {}",
        archive.path.display(),
        archive.files,
        archive.sha256
    );
    Ok(())
}

fn tables(ldraw: &Path, rebrickable: &Path, shapes: &Path, previous: Option<&Path>, out: &Path) -> Result<()> {
    let library = Library::open(ldraw)?;
    let previous = previous.map(renames::read).transpose()?.unwrap_or_default();
    let table = renames::build(&library, &previous)?;
    let catalog = catalog::build(
        &catalog::CatalogFiles::read(rebrickable)?,
        &table.renames,
        &catalog::published(shapes)?,
    );
    fs::create_dir_all(out).with_context(|| format!("creating {}", out.display()))?;
    renames::write(&table.renames, out)?;
    catalog::write(&catalog, out)?;
    renames::write_report(&table, out)?;
    for left in &table.left_out {
        eprintln!("{}: left out of the renames: {}", left.name, left.reason);
    }
    for dropped in &table.dropped {
        eprintln!("{}: rename dropped: {} is gone", dropped.name, dropped.to);
    }
    let reached = catalog.parts.iter().filter(|part| part.file.is_some()).count();
    println!(
        "{} renames, {} left out, {} dropped; {reached} of {} catalog part numbers reach a shape",
        table.renames.len(),
        table.left_out.len(),
        table.dropped.len(),
        catalog.parts.len()
    );
    Ok(())
}

fn grids(ldraw: &Path, out: &Path, names: &[String]) -> Result<()> {
    let library = Library::open(ldraw)?;
    let keys = convert::keys_for(&library, names)?;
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

fn connections(ldraw: &Path, shadow: &Path, pins_file: &Path, out: &Path, names: &[String]) -> Result<()> {
    let covers_name = pins::read_pins(pins_file)?.shadow.covers;
    let covers = pins::parse_update_name(&covers_name)
        .with_context(|| format!("the pins file's Shadow Library covers `{covers_name}`, not YYYY-RR"))?;
    let library = Library::open(ldraw)?;
    let shadow = Library::open(shadow)?;
    let keys = convert::keys_for(&library, names)?;
    let parts = connections_convert::convert(&library, &shadow, &keys, covers, out)?;
    connections_convert::write_list(&parts, out)?;
    let (mut with, mut without, mut off, mut updated) = (0, 0, 0, 0);
    for part in &parts {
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
    Ok(())
}

fn shapes(ldraw: &Path, out: &Path, names: &[String]) -> Result<()> {
    let library = Library::open(ldraw)?;
    let keys = convert::keys_for(&library, names)?;
    let parts = convert::convert(&library, &keys, out)?;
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
