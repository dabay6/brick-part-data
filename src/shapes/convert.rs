//! Converting parts to shapes: resolve, build the mesh, write the GLB, read it back and check it, for
//! every file selected for conversion, on every core (CNV-1, CNV-2, KND-1, KND-4, RUN-2).

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use rayon::prelude::*;
use serde::Serialize;

use crate::ldraw::file::Header;
use crate::ldraw::library::{Library, part_name};
use crate::ldraw::resolve::{Credits, Resolver};
use crate::shapes::check::check;
use crate::shapes::glb;
use crate::shapes::mesh::{Mesh, content_checksum};
use crate::sources::pins::sha256_bytes;
use crate::tables::names::{self, Item, Selected};
use crate::tables::renames::Rename;

/// The folder, inside the output folder, that holds the shapes.
pub const SHAPES_FOLDER: &str = "shapes";
/// The list of converted parts, inside the output folder.
pub const LIST_FILE: &str = "shapes.json";

/// One converted part, and its shape or why it has none.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PartShape {
    /// The part's name: its LDraw file name without `.dat`, in lower case.
    pub name: String,
    /// `plain` for a `Part`, `assembly` for a `Shortcut` (KND-4).
    pub kind: String,
    /// Whether a parts picker offers it (KND-4).
    pub pick: bool,
    /// Why it is converted, when it is not a plain part or plain assembly (KND-1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub converted_by: Option<Item>,
    /// Its LDraw description.
    pub description: String,
    /// Its category.
    pub category: String,
    /// Its shape, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<Shape>,
    /// Why it has no shape, when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing: Option<String>,
}

/// A part's shape file.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Shape {
    /// Its path inside the output folder.
    pub file: String,
    /// The SHA-256 of the file.
    pub sha256: String,
    /// The content checksum (OUT-2a).
    pub content_sha256: String,
    /// The step between stored positions, in LDU.
    pub step: f64,
    /// How many triangles it holds.
    pub triangles: usize,
    /// How many resolved triangles were dropped for having no area.
    pub zero_area: usize,
    /// How many resolved triangles were dropped as exact duplicates.
    pub duplicates: usize,
    /// The authors of every file the part reaches, under each license those files carry (LIC-2a).
    pub credits: Credits,
}

/// The files to convert: the parts named, such as `3001`, or, when none is named, every file NAM-2a
/// selects, with the renames table `renames`, sorted by key.
///
/// # Errors
///
/// Fails when a name is not a file in `parts/`, or names a file that is not selected for conversion,
/// or a file cannot be read.
pub fn keys_for(library: &Library, names: &[String], renames: &[Rename]) -> Result<Vec<Selected>> {
    let selected = names::work_out(library, renames)?.selected;
    if names.is_empty() {
        return Ok(selected);
    }
    let mut chosen = Vec::with_capacity(names.len());
    for name in names {
        let key = format!("{}.dat", Library::key(name));
        if !library.parts().contains(&key) {
            bail!("{name} is not a file in the library's parts folder");
        }
        match selected.iter().find(|part| part.key == key) {
            Some(part) => chosen.push(part.clone()),
            None => bail!("{name} is not selected for conversion (NAM-2a), so it is not converted"),
        }
    }
    Ok(chosen)
}

/// Converts each part in `parts`, in parallel, writing each shape that passes its checks to the
/// shapes folder in `out`. A part whose shape fails is kept with the reason (RUN-2).
///
/// # Errors
///
/// Fails when a part's file cannot be read or a shape cannot be written.
pub fn convert(library: &Library, parts: &[Selected], out: &Path) -> Result<Vec<PartShape>> {
    let folder = out.join(SHAPES_FOLDER);
    fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    let resolver = Resolver::new(library);
    parts
        .par_iter()
        .map(|part| convert_part(library, &resolver, part, out))
        .collect()
}

/// Writes the list of converted parts as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_list(parts: &[PartShape], out: &Path) -> Result<()> {
    let path = out.join(LIST_FILE);
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "parts": parts }))?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

fn convert_part(library: &Library, resolver: &Resolver, selected: &Selected, out: &Path) -> Result<PartShape> {
    let key = selected.key.as_str();
    let header = Header::read(&library.text(key)?);
    let name = part_name(key).to_owned();
    let mut part = PartShape {
        kind: if header.file_type == "Shortcut" {
            "assembly"
        } else {
            "plain"
        }
        .to_owned(),
        pick: selected.pick(),
        converted_by: selected.by,
        description: header.description.clone(),
        category: header.category().to_owned(),
        name,
        shape: None,
        missing: None,
    };
    let made = (|| -> Result<(Vec<u8>, Shape)> {
        let part_files = resolver.resolve(key)?;
        let mesh = Mesh::build(&part_files)?;
        let bytes = glb::write(&mesh, &glb::copyright(&part_files.credits))?;
        let checked = check(&part_files, &glb::read(&bytes)?)?;
        let shape = Shape {
            file: format!("{SHAPES_FOLDER}/{}.glb", part.name),
            sha256: sha256_bytes(&bytes),
            content_sha256: content_checksum(&part_files),
            step: mesh.step(),
            triangles: checked.triangles,
            zero_area: checked.zero_area,
            duplicates: checked.duplicates,
            credits: part_files.credits.clone(),
        };
        Ok((bytes, shape))
    })();
    match made {
        Ok((bytes, shape)) => {
            let path = out.join(&shape.file);
            fs::write(&path, bytes).with_context(|| format!("writing {}", path.display()))?;
            part.shape = Some(shape);
        }
        Err(error) => part.missing = Some(format!("{error:#}")),
    }
    Ok(part)
}
