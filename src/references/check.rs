//! The reference checks of a build: its shapes compared with the reference shapes (CHK-2), its
//! connection points with the reference points (CHK-5), and its grids placed as the reference
//! placements say (CHK-6). A reference made from a file that has changed since is stale: it is still
//! compared, but its failure does not fail the build (CHK-2a). Also remaking a reference from the
//! converter's own output, once the owner has looked at the part: its points as a build writes them,
//! tube points included (TCK-2).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::connections::by_hand;
use crate::connections::convert::{CONNECTIONS_FOLDER, Written, arrange};
use crate::connections::fits;
use crate::connections::inherit::Inheritance;
use crate::grids::convert::GRIDS_FOLDER;
use crate::grids::fill::Grid;
use crate::grids::overlap::{align, shared};
use crate::ldraw::library::Library;
use crate::ldraw::resolve::Resolver;
use crate::references::compare::{compare_points, compare_shape};
use crate::references::files::{
    self, PYTHON, PointsReference, ShapeReference, checksums, looked_for, reached, read_placements, read_points,
    read_shapes,
};
use crate::shapes::convert::SHAPES_FOLDER;
use crate::shapes::glb;

/// The file, inside the build's folder, that the reference checks write.
pub const REPORT_FILE: &str = "references.json";

/// What the reference checks found.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// Each shape reference (CHK-2).
    pub shapes: Vec<Outcome>,
    /// Each connection-point reference (CHK-5).
    pub points: Vec<Outcome>,
    /// Each reference placement (CHK-6).
    pub placements: Vec<PairOutcome>,
}

/// How one part compared with its reference.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    /// The part.
    pub part: String,
    /// What made the reference.
    pub made_by: String,
    /// The files the reference was made from that have changed since; empty when it is not stale.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stale: Vec<String>,
    /// How the part differs from its reference, when it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

/// How one reference placement came out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PairOutcome {
    /// What the pair shows.
    pub name: String,
    /// Whether the two grids should share a cube.
    pub overlap: bool,
    /// How many cubes they share, when both grids could be placed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared: Option<u64>,
    /// What went wrong, when the pair did not come out as it should.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

impl Report {
    /// Whether the build fails: a part differs from a reference that is not stale, or a placement
    /// did not come out as it should (RUN-2).
    #[must_use]
    pub fn fails(&self) -> bool {
        self.shapes
            .iter()
            .chain(&self.points)
            .any(|outcome| outcome.problem.is_some() && outcome.stale.is_empty())
            || self.placements.iter().any(|pair| pair.problem.is_some())
    }

    /// The parts with a stale reference, which join the review sample (CHK-2a).
    #[must_use]
    pub fn stale_parts(&self) -> BTreeSet<&str> {
        self.shapes
            .iter()
            .chain(&self.points)
            .filter(|outcome| !outcome.stale.is_empty())
            .map(|outcome| outcome.part.as_str())
            .collect()
    }

    /// How many shape references the spikes' Python converter still made, of how many (CHK-2a).
    #[must_use]
    pub fn made_by_python(&self) -> (usize, usize) {
        let python = self.shapes.iter().filter(|outcome| outcome.made_by == PYTHON).count();
        (python, self.shapes.len())
    }
}

/// Checks the build in `build`, made from `library` and `shadow`, against the references in
/// `references`.
///
/// # Errors
///
/// Fails when a reference or a source file cannot be read. A part that differs from its reference
/// is a finding of the report, not an error.
pub fn check(build: &Path, library: &Library, shadow: &Library, references: &Path) -> Result<Report> {
    let mut report = Report::default();
    for reference in read_shapes(references)? {
        let problem = (|| -> Result<()> {
            let path = build.join(SHAPES_FOLDER).join(format!("{}.glb", reference.part));
            let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
            compare_shape(&reference, &glb::read(&bytes)?)?;
            Ok(())
        })();
        report.shapes.push(Outcome {
            part: reference.part.clone(),
            made_by: reference.made_by.clone(),
            stale: reference.stale(library)?,
            problem: problem.err().map(|error| format!("{error:#}")),
        });
    }
    for reference in read_points(references)? {
        let problem = (|| -> Result<()> {
            let path = build.join(CONNECTIONS_FOLDER).join(format!("{}.json", reference.part));
            let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
            let file: PointsFile =
                serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))?;
            compare_points(&reference, &file.points)
        })();
        report.points.push(Outcome {
            part: reference.part.clone(),
            made_by: reference.made_by.clone(),
            stale: reference.stale(library, shadow)?,
            problem: problem.err().map(|error| format!("{error:#}")),
        });
    }
    for pair in read_placements(references)?.pairs {
        let mut outcome = PairOutcome {
            name: pair.name.clone(),
            overlap: pair.overlap,
            shared: None,
            problem: None,
        };
        let counted = (|| -> Result<u64> {
            let (a, b) = (grid(build, &pair.a.part)?, grid(build, &pair.b.part)?);
            let Some(aligned) = align(&pair.a.placement(), &pair.b.placement()) else {
                bail!("the two parts are not placed so that their grids line up");
            };
            Ok(shared(&a, &b, &aligned))
        })();
        match counted {
            Ok(count) => {
                outcome.shared = Some(count);
                if (count > 0) != pair.overlap {
                    outcome.problem = Some(if pair.overlap {
                        "CHK-6: the grids share no cube, and should".to_owned()
                    } else {
                        format!("CHK-6: the grids share {count} cubes, and should share none")
                    });
                }
            }
            Err(error) => outcome.problem = Some(format!("{error:#}")),
        }
        report.placements.push(outcome);
    }
    Ok(report)
}

/// A connection-point file, as the connections command writes it.
#[derive(Deserialize)]
struct PointsFile {
    points: Vec<Written>,
}

fn grid(build: &Path, part: &str) -> Result<Grid> {
    let path = build.join(GRIDS_FOLDER).join(format!("{part}.grid"));
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    Grid::from_bytes(&bytes).with_context(|| format!("reading {}", path.display()))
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

/// What a reference the converter remakes says made it: the converter at the commit it was built
/// from, and whether the working tree had uncommitted changes then (OUT-1a).
#[must_use]
pub fn made_by_converter() -> String {
    let changes = if env!("BUILD_DIRTY") == "true" {
        ", with uncommitted changes"
    } else {
        ""
    };
    match env!("BUILD_COMMIT") {
        "" => format!("the converter, at a commit it could not tell{changes}"),
        commit => format!("the converter at {commit}{changes}"),
    }
}

/// Remakes the references the part `name` has in `references`, from what the converter makes of it
/// now: its resolved triangles and its connection points, with the checksums of the files they come
/// from (CHK-2a). The points are those a build writes into the part's file, those the folder `set_by_hand`
/// holds among them: its tube points follow the others, each tube once (TCK-2, CHE-5). Returns which it remade.
///
/// # Errors
///
/// Fails when the part has no reference, or it cannot be resolved, the points placed by hand are refused, or
/// a file cannot be read or written.
pub fn remake(
    library: &Library,
    shadow: &Library,
    set_by_hand: &Path,
    references: &Path,
    name: &str,
) -> Result<Vec<&'static str>> {
    let has = |folder: &str| references.join(folder).join(format!("{name}.json")).exists();
    let (shape, points) = (has(files::SHAPES_FOLDER), has(files::POINTS_FOLDER));
    if !shape && !points {
        bail!("{name} has no reference to remake");
    }
    let key = format!("{name}.dat");
    let ldraw = reached(library, &key)?;
    let ldraw_sums: BTreeMap<String, String> = checksums(library, &ldraw)?
        .into_iter()
        .map(|(key, sha)| (key, sha.unwrap_or_default()))
        .collect();
    let mut remade = Vec::new();
    if shape {
        let resolved = Resolver::new(library).resolve(&key)?;
        let triangles = resolved
            .triangles
            .iter()
            .map(|triangle| {
                let [a, b, c] = triangle.corners;
                (triangle.color, [a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]])
            })
            .collect();
        files::write_shape(
            references,
            &ShapeReference {
                part: name.to_owned(),
                made_by: made_by_converter(),
                ldraw: ldraw_sums.clone(),
                credits: resolved.credits.clone(),
                triangles,
            },
        )?;
        remade.push("shape");
    }
    if points {
        let by_hand = by_hand::read_points(set_by_hand)?;
        let converted: BTreeSet<String> = library.parts().iter().cloned().collect();
        let settled = by_hand::settle(
            &by_hand,
            &by_hand::read_sources(set_by_hand)?,
            library,
            shadow,
            &converted,
        )?;
        let inheritance = Inheritance::new(library, shadow).with_added(settled.points);
        let mut points = arrange(&inheritance.points(&key)?).points;
        fits::fill(&mut points, &by_hand.library_groups);
        files::write_points(
            references,
            &PointsReference {
                part: name.to_owned(),
                made_by: made_by_converter(),
                types: None,
                ldraw: ldraw_sums,
                shadow: checksums(shadow, &looked_for(shadow, &ldraw)?)?,
                points,
            },
        )?;
        remade.push("connection points");
    }
    Ok(remade)
}
