//! Inheritance: a file's connection points are those of every file it references, each placed by its
//! reference, followed by its own Shadow Library file's lines in order (OUT-4). A snap's `mirror` and
//! `scale` values say whether it passes through a mirrored or scaled reference, as LDCad's meta
//! documentation gives them. A tube file has a point of this project's own besides, which passes a
//! reference by a rule of its own (GTH-1 to GTH-4).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, PoisonError, RwLock};

use anyhow::{Context, Result, bail};

use crate::connections::convert::Written;
use crate::connections::meta::{self, IDENTITY, Matrix, Meta, multiply, turn};
use crate::connections::tubes;
use crate::ldraw::file::{Line, Point};
use crate::ldraw::library::Library;

/// How far a length may be from another and still count as the same, relative to it. LDraw writes a turn with
/// rounded numbers, which change a length by up to 0.5%, and no piece of the library it stretches is stretched
/// by between 0.9% and 10% (RND-1).
const SAME_LENGTH: f64 = 0.01;
/// How near another finger point, in LDU, a mirrored one repeats it (PNT-1a).
const REPEATS_WITHIN: f64 = 2.0;
/// How far the cosine between two axes may be from 1 and still count as along the same line: less than
/// a degree.
const SAME_LINE: f64 = 1e-4;

/// One connection point, in a file's own coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct Connection {
    /// Its kind, such as `cyl` for `SNAP_CYL`.
    pub kind: String,
    /// Its position, in LDU.
    pub position: Point,
    /// Its orientation, row by row, with any scale its references gave it.
    pub orientation: Matrix,
    /// Every other value its line gives, by name in lower case, as written.
    pub values: BTreeMap<String, String>,
    /// Whether it was placed by hand, where the Shadow Library has none (PNT-3).
    pub added: bool,
    /// Whether it is a finger point that gives no `mirror` value and came through a mirrored reference
    /// on its way (PNT-1), so that it gives way to another at its place (PNT-1a).
    mirrored_finger: bool,
}

impl Connection {
    /// A point placed by hand, as its file holds it.
    #[must_use]
    pub fn by_hand(point: &Written) -> Self {
        Self {
            kind: point.kind.clone(),
            position: point.position,
            orientation: point.orientation,
            values: point.values.clone(),
            added: true,
            mirrored_finger: false,
        }
    }

    /// The tube point a tube file has of its own, at its mouth, in the file's coordinates (GTH-1).
    #[must_use]
    pub fn tube() -> Self {
        Self {
            kind: tubes::KIND.to_owned(),
            position: tubes::MOUTH,
            orientation: tubes::INTO,
            values: BTreeMap::new(),
            added: false,
            mirrored_finger: false,
        }
    }
}

/// What a file gives every file that references it: its points, and what became of the tubes on the way
/// to it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gathered {
    /// Its points, in its own coordinates, in the order they were gathered.
    pub points: Arc<Vec<Connection>>,
    /// How many tube points a reference took out of shape, and so dropped, in this file and in every file
    /// it references, once for each time a file is reached (GTH-3).
    pub dropped: usize,
    /// The coarser or finer copies of tube files it reaches, by key: they give no tube point (TUB-5).
    pub coarse: BTreeSet<String>,
}

/// Gathers the connection points of the parts of one LDraw library from one Shadow Library. Every
/// file's points are kept once gathered, with what was dropped on the way to it, in one cache all threads
/// share.
#[derive(Debug)]
pub struct Inheritance<'a> {
    library: &'a Library,
    shadow: &'a Library,
    added: BTreeMap<String, Vec<Connection>>,
    own_only: bool,
    cache: RwLock<HashMap<String, Gathered>>,
}

impl<'a> Inheritance<'a> {
    /// Gathers points from `library`'s files and `shadow`'s, its cache empty.
    #[must_use]
    pub fn new(library: &'a Library, shadow: &'a Library) -> Self {
        Self {
            library,
            shadow,
            added: BTreeMap::new(),
            own_only: false,
            cache: RwLock::new(HashMap::new()),
        }
    }

    /// Also gives each file under a key of `added` those points, after its own Shadow Library file's, so
    /// a file that references it inherits them too (PNT-3).
    #[must_use]
    pub fn with_added(mut self, added: BTreeMap<String, Vec<Connection>>) -> Self {
        self.added = added;
        self
    }

    /// Follows a file's references to its subparts, the files in `parts/s/`, and to no other file, so a part
    /// gets the points that are its own and none of a part it holds.
    #[must_use]
    pub fn own_only(mut self) -> Self {
        self.own_only = true;
        self
    }

    /// The points placed by hand for the file under `key` itself (PNT-3).
    #[must_use]
    pub fn added(&self, key: &str) -> &[Connection] {
        self.added.get(key).map_or(&[], Vec::as_slice)
    }

    /// The points of the LDraw file under `key`, in its own coordinates, in the order they were
    /// gathered.
    ///
    /// # Errors
    ///
    /// Fails when an LDraw file it reaches is missing or does not parse, the references loop back on
    /// themselves (CNV-4), or a Shadow Library file it reads does not parse or includes a file the
    /// Shadow Library lacks.
    pub fn points(&self, key: &str) -> Result<Arc<Vec<Connection>>> {
        Ok(self.gathered(key)?.points)
    }

    /// The points of the LDraw file under `key`, as [`points`](Self::points) gives them, with how many
    /// tube points were dropped on the way to it.
    ///
    /// # Errors
    ///
    /// Fails as [`points`](Self::points) does.
    pub fn gathered(&self, key: &str) -> Result<Gathered> {
        self.gathered_in(key, &mut Vec::new())
    }

    fn gathered_in(&self, key: &str, chain: &mut Vec<String>) -> Result<Gathered> {
        if let Some(hit) = self.cache.read().unwrap_or_else(PoisonError::into_inner).get(key) {
            return Ok(hit.clone());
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
        let mut out = Vec::new();
        let mut dropped = 0;
        let mut coarse = BTreeSet::new();
        if tubes::is_coarse_copy(self.library, key) {
            coarse.insert(key.to_owned());
        }
        chain.push(key.to_owned());
        for line in &file.lines {
            if let Line::Reference {
                position,
                rotation,
                file,
                ..
            } = line
            {
                let child = Library::key(file);
                if self.own_only && !child.starts_with("s/") {
                    continue;
                }
                let child = self.gathered_in(&child, chain)?;
                dropped += child.dropped;
                coarse.extend(child.coarse);
                for point in child.points.iter() {
                    match through(point, rotation, position) {
                        Some(placed) => out.push(placed),
                        None if point.kind == tubes::KIND => dropped += 1,
                        None => {}
                    }
                }
            }
        }
        chain.pop();
        if self.shadow.contains(key) {
            let lines = self.shadow_file(key)?;
            self.apply(&lines, &mut out, &IDENTITY, &[0.0; 3], true)?;
        }
        if tubes::is_tube_file(self.library, key) {
            out.push(Connection::tube());
        }
        out.extend(self.added.get(key).into_iter().flatten().cloned());
        drop_repeats(&mut out);
        let gathered = Gathered {
            points: Arc::new(out),
            dropped,
            coarse,
        };
        self.cache
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key.to_owned(), gathered.clone());
        Ok(gathered)
    }

    /// The points the Shadow Library's own file for the LDraw file under `key` gives by itself: none when it
    /// has no such file.
    ///
    /// # Errors
    ///
    /// Fails when the Shadow Library's file does not parse or includes a file the Shadow Library lacks.
    pub fn shadow_points(&self, key: &str) -> Result<Vec<Connection>> {
        let mut out = Vec::new();
        if self.shadow.contains(key) {
            self.apply(&self.shadow_file(key)?, &mut out, &IDENTITY, &[0.0; 3], true)?;
        }
        Ok(out)
    }

    fn shadow_file(&self, key: &str) -> Result<Vec<Meta>> {
        meta::parse(&self.shadow.text(key)?).with_context(|| format!("reading the Shadow Library's {key}"))
    }

    /// Applies a Shadow Library file's lines to the points gathered so far, each line's points placed
    /// by `frame` and `origin`. An included file's own includes are not followed.
    fn apply(
        &self,
        lines: &[Meta],
        out: &mut Vec<Connection>,
        frame: &Matrix,
        origin: &Point,
        follow: bool,
    ) -> Result<()> {
        for line in lines {
            match line {
                Meta::Snap {
                    kind,
                    values,
                    placements,
                } => out.extend(placements.iter().map(|placement| Connection {
                    kind: kind.clone(),
                    position: add(&turn(frame, &placement.position), origin),
                    orientation: multiply(frame, &placement.orientation),
                    values: values.clone(),
                    added: false,
                    mirrored_finger: false,
                })),
                // A tube point is not the Shadow Library's to clear, and the tube is still drawn (GTH-4).
                Meta::Clear { id } => out.retain(|point| match id {
                    None => point.kind == tubes::KIND,
                    Some(id) => !point.values.get("id").is_some_and(|own| own.eq_ignore_ascii_case(id)),
                }),
                Meta::Include { key, scale, placements } if follow => {
                    if !self.shadow.contains(key) {
                        bail!("SNAP_INCL names {key}, which is not in the Shadow Library");
                    }
                    let included = self.shadow_file(key)?;
                    let scaled = [scale[0], 0.0, 0.0, 0.0, scale[1], 0.0, 0.0, 0.0, scale[2]];
                    for placement in placements {
                        let inner = multiply(&multiply(frame, &placement.orientation), &scaled);
                        let at = add(&turn(frame, &placement.position), origin);
                        self.apply(&included, out, &inner, &at, false)?;
                    }
                }
                Meta::Include { .. } => {}
            }
        }
        Ok(())
    }
}

/// A child's point placed in its parent by a reference, or `None` when the point does not pass
/// through it. Through a mirrored reference, a point whose `mirror` is `none` is dropped, and any
/// other has one axis flipped back: z for `corZ`, y for `corY`, x otherwise. `mirror` is `cor` for a
/// `cyl` or `fgr` point that gives none, and `none` for any other. LDCad's documentation gives `none`
/// for `fgr` too, but a mirrored row of fingers is still a row of fingers (PNT-1). Through a
/// reference that scales the point's
/// axes, it is kept only as its `scale` allows: `YOnly` when only its y axis is scaled, `ROnly` when
/// its x and z axes are scaled alike and y is not, `YandR` when x and z are scaled alike, and never
/// for `none`, the default, or any other value. A tube point has no values: it passes a mirrored
/// reference with its x axis flipped back (GTH-2), and a reference that scales it as long as it stays a
/// tube a reader can use, however long the reference makes it (GTH-3).
pub(crate) fn through(point: &Connection, rotation: &Matrix, position: &Point) -> Option<Connection> {
    let mut orientation = multiply(rotation, &point.orientation);
    let before = lengths(&point.orientation);
    let after = lengths(&orientation);
    let tube = point.kind == tubes::KIND;
    if tube && tubes::fault(&orientation).is_some() {
        return None;
    }
    let scaled = [0, 1, 2].map(|axis| (after[axis] - before[axis]).abs() > SAME_LENGTH * before[axis]);
    if !tube && scaled.contains(&true) {
        let alike = (after[0] - after[2]).abs() <= SAME_LENGTH * after[0];
        let allowed = match point
            .values
            .get("scale")
            .map(|scale| scale.to_ascii_lowercase())
            .as_deref()
        {
            Some("yonly") => !scaled[0] && !scaled[2],
            Some("ronly") => !scaled[1] && alike,
            Some("yandr") => alike,
            _ => false,
        };
        if !allowed {
            return None;
        }
    }
    let mirrored = determinant(rotation) < 0.0;
    if mirrored {
        let default = if matches!(point.kind.as_str(), "cyl" | "fgr" | tubes::KIND) {
            "cor"
        } else {
            "none"
        };
        let mirror = point
            .values
            .get("mirror")
            .map_or(default, String::as_str)
            .to_ascii_lowercase();
        let axis = match mirror.as_str() {
            "none" => return None,
            "corz" => 2,
            "cory" => 1,
            _ => 0,
        };
        for row in 0..3 {
            orientation[3 * row + axis] = -orientation[3 * row + axis];
        }
    }
    Some(Connection {
        kind: point.kind.clone(),
        position: add(&turn(rotation, &point.position), position),
        orientation,
        values: point.values.clone(),
        added: point.added,
        mirrored_finger: point.mirrored_finger
            || (mirrored && point.kind == "fgr" && !point.values.contains_key("mirror")),
    })
}

/// Leaves out each finger point kept by PNT-1 that repeats one the file has in another way: one within
/// `REPEATS_WITHIN` of it whose y axis runs along the same line (PNT-1a).
fn drop_repeats(points: &mut Vec<Connection>) {
    let others: Vec<(Point, Point)> = points
        .iter()
        .filter(|point| point.kind == "fgr" && !point.mirrored_finger)
        .map(|point| (point.position, y_axis(&point.orientation)))
        .collect();
    points.retain(|point| {
        !point.mirrored_finger
            || !others.iter().any(|(position, axis)| {
                let apart = [0, 1, 2].map(|at| position[at] - point.position[at]);
                dot(&apart, &apart).sqrt() <= REPEATS_WITHIN
                    && dot(axis, &y_axis(&point.orientation)).abs() >= 1.0 - SAME_LINE
            })
    });
}

/// The direction of a matrix's y axis, of length 1.
fn y_axis(matrix: &Matrix) -> Point {
    let length = lengths(matrix)[1];
    [matrix[1], matrix[4], matrix[7]].map(|value| value / length)
}

pub(super) fn dot(a: &Point, b: &Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The lengths of a matrix's columns: how long it makes each axis.
pub(super) fn lengths(matrix: &Matrix) -> [f64; 3] {
    [0, 1, 2].map(|c| {
        (0..3)
            .map(|r| matrix[3 * r + c] * matrix[3 * r + c])
            .sum::<f64>()
            .sqrt()
    })
}

pub(super) fn determinant(r: &Matrix) -> f64 {
    r[0] * (r[4] * r[8] - r[5] * r[7]) - r[1] * (r[3] * r[8] - r[5] * r[6]) + r[2] * (r[3] * r[7] - r[4] * r[6])
}

fn add(a: &Point, b: &Point) -> Point {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
