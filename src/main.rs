//! The command-line program: one command for every step, run the same way locally and in the
//! workflows (RUN-1).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use brick_part_data::sources::archive::{self, Limits};
use brick_part_data::sources::pins::{self, PinInputs};
use clap::{Parser, Subcommand};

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
    }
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
