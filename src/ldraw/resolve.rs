//! Resolving a part: following its references to other files, applying each one's position,
//! rotation, color and winding, until only triangles and edge lines are left (CNV-3 to CNV-5). It
//! also gathers the authors and licenses of every file it reaches (LIC-2a).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, PoisonError, RwLock};

use anyhow::{Result, bail};

use crate::ldraw::file::{Color, Line, MAIN_COLOR, Point};
use crate::ldraw::library::Library;

/// A triangle in its color, corners in front-facing (counter-clockwise) order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle {
    /// The triangle's LDraw color.
    pub color: Color,
    /// Its corners.
    pub corners: [Point; 3],
}

/// An edge line in its color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    /// The line's LDraw color.
    pub color: Color,
    /// Its two ends.
    pub ends: [Point; 2],
}

/// The authors of every file a part reaches, under each license those files carry. The license is
/// `CC BY 4.0` or `CC BY 2.0` when the file's `!LICENSE` line names one, its text otherwise.
pub type Credits = BTreeMap<String, BTreeSet<String>>;

/// A resolved file: every triangle and edge line it draws, in its own coordinates, and its credits.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resolved {
    /// Its triangles, four-sided faces split in two.
    pub triangles: Vec<Triangle>,
    /// Its edge lines. Conditional lines are dropped (OUT-3).
    pub edges: Vec<Edge>,
    /// The authors and licenses of every file reached.
    pub credits: Credits,
}

/// Resolves parts of one library. Primitives, the files in `p/` that many parts reach, are resolved
/// once and kept, in one cache all threads share.
#[derive(Debug)]
pub struct Resolver<'a> {
    library: &'a Library,
    cache: RwLock<HashMap<String, Arc<Resolved>>>,
}

impl<'a> Resolver<'a> {
    /// A resolver for `library`, its cache empty.
    #[must_use]
    pub fn new(library: &'a Library) -> Self {
        Self {
            library,
            cache: RwLock::new(HashMap::new()),
        }
    }

    /// Resolves the file under `key`, in its own coordinates.
    ///
    /// # Errors
    ///
    /// Fails when a file it reaches is missing or does not parse, or the references loop back on
    /// themselves, naming the files of the loop (CNV-4).
    pub fn resolve(&self, key: &str) -> Result<Arc<Resolved>> {
        self.resolve_in(key, &mut Vec::new())
    }

    fn resolve_in(&self, key: &str, chain: &mut Vec<String>) -> Result<Arc<Resolved>> {
        if let Some(hit) = self.cache.read().unwrap_or_else(PoisonError::into_inner).get(key) {
            return Ok(Arc::clone(hit));
        }
        if let Some(start) = chain.iter().position(|seen| seen == key) {
            bail!("a reference loop: {} -> {key}", chain[start..].join(" -> "));
        }
        if !self.library.contains(key) {
            if chain.is_empty() {
                bail!("{key} is not in the library");
            }
            bail!("{key} is not in the library, reached through {}", chain.join(" -> "));
        }
        let file = self.library.read(key)?;
        let mut out = Resolved::default();
        for license in license_names(&file.header.license) {
            out.credits
                .entry(license)
                .or_default()
                .extend((!file.header.author.is_empty()).then(|| file.header.author.clone()));
        }
        chain.push(key.to_owned());
        let mut clockwise = false;
        let mut invert_next = false;
        for line in &file.lines {
            match line {
                Line::Bfc {
                    clockwise: winding,
                    invert_next: invert,
                } => {
                    clockwise = winding.unwrap_or(clockwise);
                    invert_next |= invert;
                    continue;
                }
                Line::Reference {
                    color,
                    position,
                    rotation,
                    file,
                } => {
                    let child = self.resolve_in(&Library::key(file), chain)?;
                    let flip = invert_next != (determinant(rotation) < 0.0);
                    let place = |point: &Point| moved(point, rotation, position);
                    out.triangles.extend(child.triangles.iter().map(|triangle| {
                        let [a, b, c] = triangle.corners.each_ref().map(place);
                        Triangle {
                            color: inherit(triangle.color, *color),
                            corners: if flip { [c, b, a] } else { [a, b, c] },
                        }
                    }));
                    out.edges.extend(child.edges.iter().map(|edge| Edge {
                        color: inherit(edge.color, *color),
                        ends: edge.ends.each_ref().map(place),
                    }));
                    for (license, authors) in &child.credits {
                        out.credits
                            .entry(license.clone())
                            .or_default()
                            .extend(authors.iter().cloned());
                    }
                }
                Line::Edge { color, ends } => out.edges.push(Edge {
                    color: *color,
                    ends: *ends,
                }),
                Line::Face { color, corners } => {
                    let mut corners = corners.clone();
                    if clockwise {
                        corners.reverse();
                    }
                    out.triangles.push(Triangle {
                        color: *color,
                        corners: [corners[0], corners[1], corners[2]],
                    });
                    if let Some(&fourth) = corners.get(3) {
                        out.triangles.push(Triangle {
                            color: *color,
                            corners: [corners[0], corners[2], fourth],
                        });
                    }
                }
            }
            invert_next = false;
        }
        chain.pop();
        let out = Arc::new(out);
        if self.library.is_primitive(key) {
            self.cache
                .write()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(key.to_owned(), Arc::clone(&out));
        }
        Ok(out)
    }
}

/// The names of the licenses a `!LICENSE` line's file is credited under: one for each license the line
/// names, so a file under both CC BY 2.0 and CC BY 4.0 is credited under each. LDraw writes CC BY 2.0
/// as "CCAL version 2.0".
#[must_use]
pub fn license_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    if text.contains("CC BY 2.0") || text.contains("CCAL version 2.0") {
        names.push("CC BY 2.0".to_owned());
    }
    if text.contains("CC BY 4.0") {
        names.push("CC BY 4.0".to_owned());
    }
    if names.is_empty() {
        names.push(if text.is_empty() { "no license stated" } else { text }.to_owned());
    }
    names
}

/// A child's color in its parent: the main color takes the reference's color.
fn inherit(child: Color, reference: Color) -> Color {
    if child == MAIN_COLOR { reference } else { child }
}

fn moved(point: &Point, rotation: &[f64; 9], position: &Point) -> Point {
    let row = |r: usize| rotation[3 * r] * point[0] + rotation[3 * r + 1] * point[1] + rotation[3 * r + 2] * point[2];
    [row(0) + position[0], row(1) + position[1], row(2) + position[2]]
}

fn determinant(r: &[f64; 9]) -> f64 {
    r[0] * (r[4] * r[8] - r[5] * r[7]) - r[1] * (r[3] * r[8] - r[5] * r[6]) + r[2] * (r[3] * r[7] - r[4] * r[6])
}
