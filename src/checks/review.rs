//! The review page (CHK-9): one self-contained HTML file the owner opens by double-clicking, with no
//! server, to look over the sample before publishing the release. It holds each sampled part's shape
//! and solid grid files, gzipped, since a suspect grid is mostly empty cubes, its connection points,
//! the color table, and the viewer, a bundle of three.js that the `npm run viewer` script makes from
//! `review/viewer.ts`. A print that does not sit on its plain part has its own shape there, and no
//! grid or connection points (CHK-13). It holds the sampled joints too, each with both its parts'
//! shapes and where the second is at each stop (VER-4), and what the build found that its rules for tubes
//! do not cover (TUB-5). Text from the sources reaches the page only inside its JSON,
//! with every character that could end the script escaped, and the viewer writes it into the page as
//! text, never as HTML. The page also lists the files the draft release must hold (RUN-5), so the
//! owner can check the draft against it before publishing.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use flate2::Compression;
use flate2::write::GzEncoder;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::checks::joints::Drawn;
use crate::checks::prints;
use crate::checks::report::REPORT_FILE;
use crate::checks::sample::Sampled;
use crate::connections::convert::LIST_FILE;
use crate::connections::tubes::Finds;
use crate::package::archive::SUMS_FILE;
use crate::package::colors::COLORS_FILE;
use crate::package::index::INDEX_FILE;

/// The review page, inside the folder the archive is written into.
pub const REVIEW_FILE: &str = "review.html";
/// Where the `npm run viewer` script writes the viewer.
pub const VIEWER_FILE: &str = "target/review/viewer.js";

/// What the page holds, as its JSON.
#[derive(Serialize)]
struct Data<'a> {
    version: &'a str,
    assets: Vec<Asset>,
    colors: Value,
    parts: Vec<Part<'a>>,
    joints: Vec<Joint<'a>>,
    /// What the build found that its rules for tubes do not cover (TUB-5).
    tube_finds: Finds,
}

/// The connections list as the page reads it.
#[derive(Deserialize)]
struct ListView {
    tube_finds: Finds,
}

/// A sampled joint, as the page holds it.
#[derive(Serialize)]
struct Joint<'a> {
    #[serde(flatten)]
    drawn: &'a Drawn,
    /// Each half's GLB, gzipped, in base64, the first half's first.
    shapes: Vec<String>,
}

/// A file the draft release must hold, with its SHA-256 when `SHA256SUMS` lists it.
#[derive(Serialize)]
struct Asset {
    name: String,
    sha256: Option<String>,
}

/// A sampled part, as the page holds it.
#[derive(Serialize)]
struct Part<'a> {
    name: &'a str,
    description: String,
    category: String,
    why: &'a [String],
    missing: BTreeMap<String, String>,
    /// The GLB, gzipped, in base64.
    shape: Option<String>,
    /// The connection points, as their file lists them.
    points: Option<Value>,
    /// The grid's file, gzipped, in base64.
    grid: Option<String>,
}

#[derive(Deserialize)]
struct IndexView {
    parts: Vec<PartView>,
}

#[derive(Deserialize)]
struct PartView {
    name: String,
    description: String,
    category: String,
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

impl From<prints::Outlier> for PartView {
    /// A print that does not sit on its plain part, with its own shape. The plain part's connection
    /// points and grid are drawn for it, so it has none, and the page names that part.
    fn from(outlier: prints::Outlier) -> Self {
        let apart = if outlier.apart { " and lies apart from" } else { "" };
        let why = format!(
            "it is drawn as its plain part, {}, which it reaches {:.1} LDU beyond{apart}",
            outlier.plain, outlier.beyond
        );
        let mut missing: BTreeMap<String, String> = ["connections", "grid"]
            .map(|output| (output.to_owned(), why.clone()))
            .into();
        missing.extend(outlier.missing.map(|reason| ("shape".to_owned(), reason)));
        Self {
            name: outlier.print,
            description: outlier.description,
            category: outlier.category,
            shape: outlier.shape.map(|file| FileView { file }),
            connections: None,
            grid: None,
            missing,
        }
    }
}

/// Writes the review page of the build in `build`, release `version`, for `sample` and
/// `joints`, into `out`, with `viewer`, the viewer's script. Returns the page's path.
///
/// # Errors
///
/// Fails when `SHA256SUMS` in `out` cannot be read or holds a line that is not a checksum and a name,
/// a sampled part is in neither the index nor the report on the prints, a joint's part has no shape, a file of the build cannot be
/// read, the connections list cannot, the viewer's script could end its script element, or the page cannot
/// be written.
pub fn write(
    build: &Path,
    version: &str,
    sample: &[Sampled],
    joints: &[Drawn],
    viewer: &str,
    out: &Path,
) -> Result<PathBuf> {
    let assets = assets(out)?;
    let index: IndexView = serde_json::from_str(&read_text(&build.join(INDEX_FILE))?)
        .with_context(|| format!("reading {}", build.join(INDEX_FILE).display()))?;
    let outliers = prints::read(build)?.outliers.into_iter().map(PartView::from);
    let mut by_name: BTreeMap<String, PartView> = index
        .parts
        .into_iter()
        .chain(outliers)
        .map(|part| (part.name.clone(), part))
        .collect();
    let joints = joints
        .iter()
        .map(|drawn| {
            let shape = |name: &String| {
                let shape = by_name.get(name).and_then(|part| part.shape.as_ref());
                read_packed(
                    build,
                    shape.with_context(|| format!("{name} is in a sampled joint, but has no shape"))?,
                )
            };
            let shapes = drawn.parts.iter().map(shape).collect::<Result<_>>()?;
            Ok(Joint { drawn, shapes })
        })
        .collect::<Result<_>>()?;
    let mut parts = Vec::with_capacity(sample.len());
    for sampled in sample {
        let part = by_name.remove(&sampled.name).with_context(|| {
            format!(
                "the sampled part {} is in neither the index nor the report on the prints",
                sampled.name
            )
        })?;
        let points = match &part.connections {
            Some(file) => {
                let text = read_text(&build.join(&file.file))?;
                let mut value: Value = serde_json::from_str(&text).with_context(|| format!("reading {}", file.file))?;
                let points = value
                    .get_mut("points")
                    .map(Value::take)
                    .with_context(|| format!("{} holds no points", file.file))?;
                Some(points)
            }
            None => None,
        };
        parts.push(Part {
            name: &sampled.name,
            description: part.description,
            category: part.category,
            why: &sampled.why,
            missing: part.missing,
            shape: part.shape.map(|file| read_packed(build, &file)).transpose()?,
            points,
            grid: part.grid.map(|file| read_packed(build, &file)).transpose()?,
        });
    }
    let mut colors: Value = serde_json::from_str(&read_text(&build.join(COLORS_FILE))?)
        .with_context(|| format!("reading {}", build.join(COLORS_FILE).display()))?;
    let colors = colors
        .get_mut("colors")
        .map(Value::take)
        .with_context(|| format!("{COLORS_FILE} holds no colors"))?;
    let list: ListView = serde_json::from_str(&read_text(&build.join(LIST_FILE))?)
        .with_context(|| format!("reading {}", build.join(LIST_FILE).display()))?;
    let data = Data {
        version,
        assets,
        colors,
        parts,
        joints,
        tube_finds: list.tube_finds,
    };
    let page = page(&serde_json::to_string(&data)?, viewer)?;
    let path = out.join(REVIEW_FILE);
    fs::write(&path, page).with_context(|| format!("writing {}", path.display()))?;
    Ok(path)
}

/// The page, holding `data`, JSON, and `viewer`, the viewer's script.
///
/// # Errors
///
/// Fails when the viewer's script holds `</script` or `<!--`, either of which could end its script
/// element early.
pub fn page(data: &str, viewer: &str) -> Result<String> {
    let lower = viewer.to_ascii_lowercase();
    if lower.contains("</script") || lower.contains("<!--") {
        bail!("the viewer's script holds `</script` or `<!--`, which would end it early in the page");
    }
    Ok(format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"{POLICY}\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>Part data review</title>\n<style>\n{STYLE}</style>\n</head>\n<body>\n\
         <nav id=\"parts\"></nav>\n<main>\n<header id=\"part\"></header>\n<div id=\"view\"></div>\n</main>\n\
         <script type=\"application/json\" id=\"data\">{}</script>\n<script>\n{viewer}\n</script>\n\
         </body>\n</html>\n",
        script_json(data)
    ))
}

/// What the page may load and run: its own inline script and style, and the WebAssembly the meshopt
/// decoder compiles from bytes it carries. Nothing is fetched.
const POLICY: &str = "default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval'; \
                      style-src 'unsafe-inline'; img-src data: blob:";

/// The page's layout: the list of parts on the left, the part on the right. The drawing area may get
/// smaller than its picture and cuts off what overflows it, so it takes the room the text above it
/// leaves, and the page does not grow past the window (PGE-4). Each group of the list is a `details`
/// whose `summary` holds its heading, and the two controls for the groups stand side by side above the
/// first (PGE-6, PGE-8).
const STYLE: &str = "body { margin: 0; display: flex; height: 100vh; font: 14px system-ui, sans-serif; }
nav { width: 22rem; overflow-y: auto; border-right: 1px solid #ccc; }
nav button { display: block; width: 100%; padding: 0.4rem 0.6rem; border: 0; border-bottom: 1px solid #eee;
  background: none; text-align: left; font: inherit; cursor: pointer; }
nav button[aria-current] { background: #dde8f5; }
nav small { display: block; color: #555; }
nav section { padding: 0 0.6rem; border-bottom: 1px solid #ccc; }
nav li { overflow-wrap: anywhere; }
nav summary { padding: 0.3rem 0.6rem; border-bottom: 1px solid #ccc; background: #eee; cursor: pointer; }
nav h3 { display: inline; margin: 0; font-size: 0.85rem; }
nav .groups { display: flex; gap: 0.4rem; margin: 0; padding: 0.4rem 0.6rem; border-bottom: 1px solid #ccc; }
nav .groups button { width: auto; padding: 0.2rem 0.5rem; border: 1px solid #999; border-radius: 3px; }
main { flex: 1; display: flex; flex-direction: column; min-width: 0; }
header { padding: 0.6rem 1rem; border-bottom: 1px solid #ccc; }
header h1 { margin: 0 0 0.2rem; font-size: 1.1rem; }
header p { margin: 0.2rem 0; }
#view { flex: 1; position: relative; min-height: 0; overflow: hidden; }
#view canvas { display: block; }
";

/// JSON made safe to stand inside a script element: every `<`, `>` and `&`, and the two line
/// separators JavaScript once refused in strings, written as escapes. In JSON they occur only inside
/// strings, where an escape means the same character.
#[must_use]
pub fn script_json(json: &str) -> String {
    let mut safe = String::with_capacity(json.len());
    for character in json.chars() {
        match character {
            '<' | '>' | '&' | '\u{2028}' | '\u{2029}' => {
                let _ = write!(safe, "\\u{:04x}", u32::from(character));
            }
            _ => safe.push(character),
        }
    }
    safe
}

/// `bytes` gzipped.
///
/// # Panics
///
/// Never: gzip writes only into memory here, which cannot fail.
#[must_use]
pub fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(bytes)
        .expect("gzip writes only into memory, which cannot fail");
    encoder
        .finish()
        .expect("gzip writes only into memory, which cannot fail")
}

/// `bytes` in base64, with padding (RFC 4648).
#[must_use]
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = chunk
            .iter()
            .enumerate()
            .fold(0_u32, |word, (at, &byte)| word | u32::from(byte) << (16 - 8 * at));
        for at in 0..4 {
            if at <= chunk.len() {
                let six = (word >> (18 - 6 * at)) & 0x3f;
                text.push(char::from(ALPHABET[six as usize]));
            } else {
                text.push('=');
            }
        }
    }
    text
}

/// The files the draft release must hold (RUN-5): each file `SHA256SUMS` in `out` lists, with its
/// SHA-256, then `SHA256SUMS` itself, the run report and the review page.
fn assets(out: &Path) -> Result<Vec<Asset>> {
    let sums = read_text(&out.join(SUMS_FILE))?;
    let mut assets = Vec::new();
    for line in sums.lines() {
        let (sha256, name) = line
            .split_once("  ")
            .with_context(|| format!("{SUMS_FILE} holds a line that is not a checksum and a name: {line}"))?;
        assets.push(Asset {
            name: name.to_owned(),
            sha256: Some(sha256.to_owned()),
        });
    }
    assets.extend([SUMS_FILE, REPORT_FILE, REVIEW_FILE].map(|name| Asset {
        name: name.to_owned(),
        sha256: None,
    }));
    Ok(assets)
}

/// The file `file` of the build in `build`, gzipped, in base64.
fn read_packed(build: &Path, file: &FileView) -> Result<String> {
    let path = build.join(&file.file);
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    Ok(base64(&gzip(&bytes)))
}

fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}
