//! Writing connection points: for every part, its points after inheritance, each identical point
//! once, its tube points after the others and each tube once, in one file in a folder of their own,
//! checked against the part's shape, and a list of every part with its file or why it has none, and
//! what became of its tubes (OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a, RUN-2, GTH-5 to GTH-8, TCK-3).

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::connections::by_hand::{JointKind, Report};
use crate::connections::check::{OffPart, off_part_but};
use crate::connections::direction::point_out;
use crate::connections::fits::{self, Fits};
use crate::connections::inherit::{Connection, Inheritance};
use crate::connections::tubes;
use crate::joints::by_hand::Out;
use crate::ldraw::file::Header;
use crate::ldraw::library::{Library, part_name};
use crate::ldraw::resolve::Resolver;
use crate::sources::pins::sha256_bytes;

/// The folder, inside the output folder, that holds the connection-point files. It holds nothing
/// else, so the Shadow Library's share-alike license covers only it (OUT-7).
pub const CONNECTIONS_FOLDER: &str = "connections";
/// The list of parts and their connection points, inside the output folder.
pub const LIST_FILE: &str = "connections.json";
/// Why a part that the Shadow Library gives nothing has no connection-point file.
pub const NO_POINTS: &str = "the Shadow Library gives it no connection points";

/// One part, and its connection points or why it has none.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PartConnections {
    /// The part's name: its LDraw file name without `.dat`, in lower case.
    pub name: String,
    /// Its connection-point file, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Connections>,
    /// Why it has none, when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing: Option<String>,
    /// What became of its tubes, when it draws any with a tube file (TCK-3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tubes: Option<PartTubes>,
}

/// What became of the tubes a part draws with a tube file.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct PartTubes {
    /// How many tube points its file holds.
    pub points: usize,
    /// How many were left out for repeating one before them (GTH-6).
    pub repeats: usize,
    /// Of those, the ones placed by hand for this part, by their positions as its entry gives them: the
    /// entry is no longer needed (HND-1).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub repeats_by_hand: Vec<[f64; 3]>,
    /// How many a reference took out of shape on the way to the part, and so dropped (GTH-3).
    pub dropped: usize,
}

/// What a run of the converter made: every part's entry, and what it found in the libraries.
#[derive(Clone, Debug, PartialEq)]
pub struct Converted {
    /// Every part, with its connection points or why it has none.
    pub parts: Vec<PartConnections>,
    /// What the rules for tubes do not cover (TUB-5).
    pub finds: tubes::Finds,
}

/// A part's connection-point file.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Connections {
    /// Its path inside the output folder.
    pub file: String,
    /// The SHA-256 of the file.
    pub sha256: String,
    /// The content checksum (OUT-2a).
    pub content_sha256: String,
    /// How many points it holds.
    pub points: usize,
    /// How many of them are fit points whose partner is in the part already (FUL-1).
    #[serde(skip_serializing_if = "is_zero")]
    pub filled: usize,
    /// The points that are not on the part's shape (CHK-4).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub off_part: Vec<OffPart>,
    /// The LDraw update the part's own file was changed in, `YYYY-RR`, when that is later than the
    /// update the Shadow Library covers (CHK-4a).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_after_shadow: Option<String>,
}

/// Whether a count is left out of the list: when it is none.
#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde calls it with a reference")]
fn is_zero(count: &usize) -> bool {
    *count == 0
}

/// One point as its file holds it: positions to the nearest 1/64 LDU, orientations to six decimals.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Written {
    /// Its kind, such as `cyl`.
    #[serde(rename = "type")]
    pub kind: String,
    /// Its position, in LDU, in the part's coordinates.
    pub position: [f64; 3],
    /// Its orientation, row by row.
    pub orientation: [f64; 9],
    /// Every other value the Shadow Library gives it, by name.
    pub values: BTreeMap<String, String>,
    /// Whether it was placed by hand, where the Shadow Library has none; left out when it was not
    /// (PNT-3).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub added: bool,
    /// Whether it is a fit point whose partner is in the part already, so that it takes no other (FUL-1);
    /// left out when it is not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub filled: bool,
    /// For a ball or a socket that turns freely, the way the ball's stem leaves it or the socket opens, of
    /// length 1, in the part's coordinates; none when its shape gives no single way (JNT-3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out: Option<[f64; 3]>,
    /// With `out`, the part's up made square to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub up: Option<[f64; 3]>,
    /// Whether `out` was set by hand (FIX-2); left out when it was not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub out_by_hand: bool,
}

impl Written {
    /// The point, rounded.
    #[must_use]
    pub fn new(point: &Connection) -> Self {
        Self {
            kind: point.kind.clone(),
            position: point.position.map(|value| round(value, 64.0)),
            orientation: point.orientation.map(round_direction),
            values: point.values.clone(),
            added: point.added,
            filled: false,
            out: None,
            up: None,
            out_by_hand: false,
        }
    }

    /// The point as one line of JSON, its fields in a fixed order: its canonical form (OUT-2a).
    ///
    /// # Panics
    ///
    /// Never: JSON can hold any point, since its fields are numbers, strings and a map by string.
    #[must_use]
    pub fn canonical(&self) -> String {
        serde_json::to_string(self).expect("a point's fields are numbers and strings, which always write")
    }
}

/// An entry of a direction, rounded as the files hold it.
pub(crate) fn round_direction(value: f64) -> f64 {
    round(value, 1e6)
}

/// A value to the nearest `1 / per`, with no negative zero.
fn round(value: f64, per: f64) -> f64 {
    (value * per).round() / per + 0.0
}

/// The points rounded, each identical point once, in the order they were gathered.
#[must_use]
pub fn unique(points: &[Connection]) -> Vec<Written> {
    let mut seen = HashSet::new();
    points
        .iter()
        .map(Written::new)
        .filter(|point| seen.insert(point.canonical()))
        .collect()
}

/// A part's points as its file holds them.
#[derive(Clone, Debug, PartialEq)]
pub struct Arranged {
    /// The points: those that are not tube points, then the tube points.
    pub points: Vec<Written>,
    /// The tube points left out for repeating one before them (GTH-6).
    pub repeats: Vec<Written>,
}

/// The points as a part's file holds them: every point that is not a tube point where [`unique`] puts
/// it, so in the place it has without tubes, then the tube points in the order they were gathered, less
/// each that repeats one kept before it (GTH-6, GTH-7).
#[must_use]
pub fn arrange(points: &[Connection]) -> Arranged {
    let mut kept: Vec<Written> = unique(points)
        .into_iter()
        .filter(|point| point.kind != tubes::KIND)
        .collect();
    let others = kept.len();
    let mut repeats = Vec::new();
    for tube in points
        .iter()
        .filter(|point| point.kind == tubes::KIND)
        .map(Written::new)
    {
        if kept[others..].iter().any(|before| tubes::repeats(before, &tube)) {
            repeats.push(tube);
        } else {
            kept.push(tube);
        }
    }
    Arranged { points: kept, repeats }
}

/// The content checksum of a part's points: the SHA-256 of their canonical forms, sorted, one a line
/// (OUT-2a).
#[must_use]
pub fn content_checksum(points: &[Written]) -> String {
    let mut lines: Vec<String> = points.iter().map(Written::canonical).collect();
    lines.sort();
    let mut text = String::new();
    for line in lines {
        text.push_str(&line);
        text.push('\n');
    }
    sha256_bytes(text.as_bytes())
}

/// What is set by hand that a part's file takes besides the points added to it.
#[derive(Clone, Copy, Debug)]
pub struct ByHand<'a> {
    /// The ball points whose `out` is corrected.
    pub outs: &'a [Out],
    /// The Shadow Library's groups whose points are fit points (HAN-6).
    pub library_groups: &'a BTreeSet<String>,
}

/// Gathers the connection points of each part under `keys`, in parallel, writing each part's file to the
/// connections folder in `out`. `added` holds the points placed by hand, by the key of the file each belongs
/// to, and `by_hand` what else is set by hand. `covers` is the last LDraw update the
/// Shadow Library covers, as (year, number). A part with no points is kept with the reason (RUN-2). What
/// the libraries hold that the rules for tubes do not cover is found on the way (TUB-5).
///
/// # Errors
///
/// Fails when a part's file cannot be read, a file cannot be written, or a tube file's Shadow Library file
/// does not parse.
pub fn convert(
    library: &Library,
    shadow: &Library,
    added: BTreeMap<String, Vec<Connection>>,
    by_hand: ByHand,
    keys: &[String],
    covers: (u16, u16),
    out: &Path,
) -> Result<Converted> {
    let folder = out.join(CONNECTIONS_FOLDER);
    fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    let inheritance = Inheritance::new(library, shadow).with_added(added);
    let resolver = Resolver::new(library);
    let parts = keys
        .par_iter()
        .map(|key| convert_part(library, &inheritance, &resolver, by_hand, key, covers, out))
        .collect::<Result<_>>()?;
    let finds = tubes::finds(library, &inheritance, keys)?;
    Ok(Converted { parts, finds })
}

/// Writes the list of parts and their connection points, what became of the points placed by hand,
/// `by_hand`, what the build knows of fit points, `fits`, and what the rules for tubes do not cover, as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_list(converted: &Converted, by_hand: &Report, fits: &Fits, out: &Path) -> Result<()> {
    let path = out.join(LIST_FILE);
    let list = serde_json::json!({
        "by_hand": by_hand,
        "fits": fits,
        "parts": converted.parts,
        "tube_finds": converted.finds,
    });
    let mut text = serde_json::to_string_pretty(&list)?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// The positions, as its entry gives them, of the tube points placed by hand for a part, `own`, that are
/// among `repeats`. A part's own points by hand are gathered last, so of several that a file holds as the
/// same point, the last are the ones left out: the first may be the one kept (HND-1).
fn repeats_by_hand(own: &[Connection], mut repeats: Vec<Written>) -> Vec<[f64; 3]> {
    let mut positions: Vec<[f64; 3]> = own
        .iter()
        .rev()
        .filter(|point| point.kind == tubes::KIND)
        .filter_map(|point| {
            let at = repeats.iter().position(|repeat| *repeat == Written::new(point))?;
            repeats.swap_remove(at);
            Some(point.position)
        })
        .collect();
    positions.reverse();
    positions
}

fn convert_part(
    library: &Library,
    inheritance: &Inheritance,
    resolver: &Resolver,
    by_hand: ByHand,
    key: &str,
    covers: (u16, u16),
    out: &Path,
) -> Result<PartConnections> {
    let header = Header::read(&library.text(key)?);
    let mut part = PartConnections {
        name: part_name(key).to_owned(),
        connections: None,
        missing: None,
        tubes: None,
    };
    let made = (|| -> Result<(PartTubes, Option<(String, Connections)>)> {
        let gathered = inheritance.gathered(key)?;
        let Arranged { mut points, repeats } = arrange(&gathered.points);
        let others = points.iter().filter(|point| point.kind != tubes::KIND).count();
        let tubes = PartTubes {
            points: points.len() - others,
            repeats: repeats.len(),
            repeats_by_hand: repeats_by_hand(inheritance.added(key), repeats),
            dropped: gathered.dropped,
        };
        if points.is_empty() {
            return Ok((tubes, None));
        }
        let filled = fits::fill(&mut points, by_hand.library_groups);
        let triangles = resolver.resolve(key)?;
        point_out(&mut points, &part.name, &triangles.triangles, by_hand.outs);
        // A fit point placed by hand stands in the open middle of a tire, a wheel or a frame (CHE-3).
        let in_the_open = |at: usize| {
            let point = &points[at];
            point.added && JointKind::of(&point.kind, &point.values).is_some_and(JointKind::is_fit)
        };
        let mut text = serde_json::to_string_pretty(&serde_json::json!({ "points": points }))?;
        text.push('\n');
        let connections = Connections {
            file: format!("{CONNECTIONS_FOLDER}/{}.json", part.name),
            sha256: sha256_bytes(text.as_bytes()),
            content_sha256: content_checksum(&points),
            points: points.len(),
            filled,
            off_part: off_part_but(
                &triangles.triangles,
                &points.iter().map(|point| point.position).collect::<Vec<_>>(),
                in_the_open,
            ),
            // A tube point comes from the LDraw files themselves, and cannot be out of step with them
            // (GTH-8).
            updated_after_shadow: header
                .update
                .filter(|update| *update > covers && others > 0)
                .map(|(year, number)| format!("{year}-{number:02}")),
        };
        Ok((tubes, Some((text, connections))))
    })();
    match made {
        Ok((tubes, file)) => {
            part.tubes = (tubes != PartTubes::default()).then_some(tubes);
            if let Some((text, connections)) = file {
                let path = out.join(&connections.file);
                fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
                part.connections = Some(connections);
            } else {
                part.missing = Some(NO_POINTS.to_owned());
            }
        }
        Err(error) => part.missing = Some(format!("{error:#}")),
    }
    Ok(part)
}
