# Part-data converter, plan 3 of 7: connection points from the Shadow Library: implementation plan

<!-- The words this plan's tasks add to the project's word list, for this file before they run. -->
<!-- cspell:words corz ronly yand yandr yonly -->

**Goal:** Gather every plain part's and plain assembly's connection points from the LDCad Shadow Library, through every file the part references, into one flat file per part in a folder of their own, each checked against the part's shape and listed with its content checksum, or why the part has none.

**Architecture:** A new area of the library crate, `connections`, a module with four children beside `ldraw` and `shapes`. `meta` reads a Shadow Library file's `!LDCAD SNAP_*` lines, expanding each grid. `inherit` gathers a file's points: those of every file its LDraw references reach, placed by each reference, then its own Shadow Library lines in order, with includes, clears, and the `mirror` and `scale` rules. It keeps every file's points in one cache all threads share. `check` runs CHK-4 against the triangles `ldraw::resolve` gives, and `convert` does this for every part on every core, writes `<out>/connections/<name>.json`, and lists every part in `<out>/connections.json`. A new `connections` command runs it (RUN-1). The Shadow Library is opened with `ldraw::library::Library`, since it has LDraw's `parts/` and `p/` layout. The index, run report and credits come in plan 6; they read the list this plan writes.

**Spec:** docs/specs/2026-12-14-part-data-converter-design.md

**Implements:** OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a

Plan 3 of 7 stacked pull requests: 1 sources, 2 shapes, 3 connection points, 4 solid grids, 5 tables, 6 package, 7 publishing. OUT-2a is implemented here for connection points, as plan 2 did for shapes. CHK-5, the reference connection points, moves to plan 6 with CHK-2 and CHK-2a (owner's call): plan 6 makes both kinds of reference from the spikes' Python converter and checks both for staleness. CHK-4's and CHK-4a's findings are in the list this plan writes; plan 6's run report lists them and its review page samples them (CHK-9). LIC-2's share-alike license for these files, and LIC-3's credits, come with the package in plan 6; this plan keeps the files apart so that license covers only them (OUT-7). The converter is written fresh: the spikes are a reference only (CNV-1a).

## Global constraints

- Rust, pinned to toolchain 1.100.1, `Cargo.lock` committed; every dependency pinned with `=` and a comment saying why it is there (REP-1). This plan adds no dependency.
- The gates pass on every commit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` (pedantic, `missing_docs`, `unsafe_code` denied, `unwrap_used` outside tests), `cargo test --locked`, `npm run spell`. A lint is fixed, or silenced on the smallest item with `#[expect(..., reason = "...")]`.
- American spelling in everything written; LDCad's own values (`YandR`, `corZ`) and LDraw's words are quoted as they are.
- A part's connection points are one file holding a flat list: every point the part has after inheritance (its own Shadow Library file, the files it includes, and the files its LDraw references reach, with the clear rules applied), each with its type, position, orientation and every other value the Shadow Library has for it, in LDraw's coordinates (LDU, the part's own origin). A grid is expanded into one point per position. Nothing the Shadow Library gives is matched; matching is the reader's job (OUT-4).
- Connection-point files are in their own folder, apart from shapes and solid grids (OUT-7).
- A content checksum is the SHA-256 of a canonical form that does not change with the encoding, the order of work or the thread count: for connection points, each point as its fields in a fixed order, the list sorted (OUT-2a).
- CHK-4: each point is inside the part's bounding box grown by 1 LDU, and within 8 LDU of the part's surface. A point that fails is reported, not withheld.
- CHK-4a: a part whose own file's `UPDATE YYYY-RR` is later, by year and then by number, than the LDraw update the pins file records the Shadow Library as covering, and which has connection points, is listed.
- A part that fails its connection points is still listed, with the reason (RUN-2). A reference loop stops that branch and names the loop's files (CNV-4). File names are matched without regard to case, with `\` and `/` the same (CNV-3).
- No product name in any name, path or file name; no machine, person's computer or the application's repository named in anything committed.

## Decisions

- A point identical to one already gathered (same type, same values, the same position to 1/64 LDU and orientation to six decimals) is written once, in the order first gathered; points that differ in anything are all kept. Owner's call. Brick 3003 shows why: its LDraw file references subpart `s\3003s01.dat` and its Shadow Library file also includes it, so each socket arrives twice. The spikes' converter wrote each once too.
- CHK-5 moves to plan 6, with CHK-2. Owner's call.
- Inheritance follows LDCad's meta documentation (melkert.net, LDCad tech, meta), read during planning, and the spikes' converter where the documentation is silent. Session's call on the silent parts:
  - A file's points are gathered from every type 1 reference, through parts, subparts and primitives alike, each placed by the reference's position and rotation, before the file's own Shadow Library lines, which are applied in their order.
  - `SNAP_CLEAR` drops the points gathered so far, all of them, or those whose `id` matches, case ignored (the library writes both `[id=axleHole]` and `[ID=axleHole]`).
  - `SNAP_INCL` brings in the included Shadow Library file's own lines at each of its placements, scaled by its `scale` vector; that file's own includes are not followed ("This is done non recursively"), and its LDraw references are not read. A clear in an included file clears the including file's points: 2780, the demo's pin, gets its two points only this way, through `3673.dat`, whose first line is a clear.
  - Through a mirrored reference (a negative determinant), a point whose `mirror` is `none` is dropped; any other has one axis flipped back, z for `corZ` (one file uses it), y for `corY`, x otherwise. `mirror` defaults to `cor` for `SNAP_CYL` and `none` for the other kinds, as the documentation's table gives them.
  - Through a reference that changes the length of any of the point's axes, the point is kept only as its `scale` allows: `YOnly` when only its y axis changes, `ROnly` when x and z change alike and y does not, `YandR` when x and z change alike; never for `none`, the default, or another value. On the pinned library these two rules drop points about 1,700 times across the files they pass through, mostly studs on squashed or stretched stud primitives, which LDCad would not snap either.
  - The orientation written is the product of the matrices the point passed through, so a scale a point is allowed to keep stays in it.
- A grid is `[C] count [C] count step step` for x and z, or three counts and three steps for x, y and z: the pinned Shadow Library has 3,368 grids of the first form and 93 of the second, such as `1 3 1 0 62 0`. An axis marked `C` is centered; the others start at the position. The grid steps along the line's orientation. A grid of more than 10,000 positions is refused, so a hostile file cannot fill the memory; the largest real one is a 48 x 48 baseplate's 2,304. Session's call.
- Parsing is strict, as plan 2's is: a connection line whose values do not read, a `SNAP_INCL` naming a file the Shadow Library lacks, or an LDraw file that fails fails the part's points, with the file and line. Other `!LDCAD` lines (`MIRROR_INFO`, `HINTS`) and commented-out lines are ignored. Session's call.
- Each point is written as `{"type", "position", "orientation", "values"}`: the type is the meta's name after `SNAP_` in lower case (`cyl`, `clp`, `fgr`, `gen`); the position is rounded to 1/64 LDU, as the shapes are; the orientation's nine numbers, row by row, are rounded to six decimals; `values` holds every other value by its name in lower case, its text as written, without `pos`, `ori` and `grid`, which the position and orientation already give. The canonical form of OUT-2a is that point as one line of JSON, so the checksum covers exactly what the file says. Session's call.
- `<out>/connections.json` lists every part by name with either its file (path, SHA-256, content checksum, point count, the points CHK-4 finds off the part, and the part's update when CHK-4a lists it) or why it has none. A part the Shadow Library gives nothing is listed with that reason and printed only in the counts; any other reason is printed on standard error too. Session's call.
- CHK-4 tests each point against the part's resolved triangles, which LDraw's files give whether or not the shape passed its own checks. Triangles are sorted into 8 LDU cubes, so a point is tested only against triangles that can be within 8 LDU of it. The numbers stay the spec's 1 and 8 LDU: on the pinned library, 2,593 of 165,977 points in 382 parts are further than 8 LDU from the surface, nearly all of them sockets under large hollow parts (large-stud plates and bricks, old bricks), where the socket's point is at the open bottom far from any wall; 4 are outside the box. They are reported, as CHK-4 says. Session's call; plan 6's review page samples them.
- The `connections` command reads the pins file for the update the Shadow Library covers, rather than taking it as a flag, so a local build uses the same value as the workflow. `sources::pins::parse_update_name` becomes public for it. Session's call.
- During planning the code was compiled and run on a scratch copy: every task's stage passes the four gates; on the pinned sources the whole library took 6.9 s and peaked at 915 MB on 16 threads; 6,461 parts have points and 1,360 have none, with no part failing; one thread and sixteen wrote the same list; and 3003, 3701 and 2780 hold the points CHK-5 describes (four studs and four sockets 20 LDU apart and lined up, three holes 20 LDU apart with parallel axes, and one pin cylinder along one axis).

## Review focus

- **The inheritance rules where LDCad's documentation is silent.** The tests pin each rule on made-up files; whether they match LDCad on the real library shows only on real parts. Task 5's run checks the demo parts, and plan 6's review page draws the points of a sample.
- **Points CHK-4 flags.** 382 parts on the pinned library, mostly hollow undersides. Plan 6 lists them and samples up to 20; if most turn out right, the distance is the number to tune, with the reason.
- **Mirror and scale.** Dropping points through scaled references is LDCad's rule; a part that loses a stud this way shows in the counts and on the review page, not in a test.
- **Memory and time on the runner.** 915 MB and 6.9 s on 16 local threads; plan 7 measures the hosted runner.
### Task 1: Read the Shadow Library's connection lines

**Implements:** OUT-4

**Test:** `cargo test --locked --test meta`

**Files:** `tests/meta.rs`, `src/lib.rs`, `src/connections.rs`, `src/connections/meta.rs`

**Interfaces:**
- Consumes: `ldraw::file::Point` and `ldraw::library::Library::key` from plan 2.
- Produces: the module `connections`, and in it `meta::{Matrix, IDENTITY, GRID_LIMIT, Placement, Meta, parse, turn, multiply}`: `parse(&str) -> Result<Vec<Meta>>` gives each `Snap { kind, values, placements }`, `Include { key, scale, placements }` and `Clear { id }` line in order, each grid expanded.

- [ ] **Step 1: Write the failing test**

```rust path=tests/meta.rs
//! OUT-4: reading the Shadow Library's connection lines, with each grid expanded to one placement per
//! position.

use std::collections::BTreeMap;

use brick_part_data::connections::meta::{IDENTITY, Meta, Placement, parse};

fn positions(meta: &Meta) -> Vec<[f64; 3]> {
    let (Meta::Snap { placements, .. } | Meta::Include { placements, .. }) = meta else {
        panic!("{meta:?} has no placements");
    };
    placements.iter().map(|placement| placement.position).collect()
}

#[test]
fn reads_a_snap_with_its_values_and_no_grid() {
    let lines = parse(
        "0 LDCad shadow info for \"Stud\"\n\
         0 !LICENSE CC BY-SA 4.0, see LICENSE.md\n\
         0 !LDCAD SNAP_CYL [ID=studC] [gender=M] [caps=one] [secs=R 6 4] [pos=0 -4 0] [ori=1 0 0 0 -1 0 0 0 -1]\r\n",
    )
    .unwrap();
    let values: BTreeMap<String, String> = [("caps", "one"), ("gender", "M"), ("id", "studC"), ("secs", "R 6 4")]
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .into();
    assert_eq!(
        lines,
        [Meta::Snap {
            kind: "cyl".to_owned(),
            values,
            placements: vec![Placement {
                orientation: [1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, -1.0],
                position: [0.0, -4.0, 0.0],
            }],
        }]
    );
}

#[test]
fn expands_a_grid_centered_or_from_its_position() {
    let lines = parse(
        "0 !LDCAD SNAP_CYL [gender=F] [pos=0 24 0] [grid=C 2 C 2 20 20]\n\
         0 !LDCAD SNAP_CYL [gender=F] [pos=5 0 0] [grid=3 1 20 0]\n",
    )
    .unwrap();
    assert_eq!(
        positions(&lines[0]),
        [
            [-10.0, 24.0, -10.0],
            [-10.0, 24.0, 10.0],
            [10.0, 24.0, -10.0],
            [10.0, 24.0, 10.0]
        ]
    );
    assert_eq!(
        positions(&lines[1]),
        [[5.0, 0.0, 0.0], [25.0, 0.0, 0.0], [45.0, 0.0, 0.0]]
    );
}

#[test]
fn expands_a_grid_with_a_y_axis() {
    let lines = parse("0 !LDCAD SNAP_CYL [grid=1 3 1 0 62 0]\n").unwrap();
    assert_eq!(
        positions(&lines[0]),
        [[0.0, 0.0, 0.0], [0.0, 62.0, 0.0], [0.0, 124.0, 0.0]]
    );
}

#[test]
fn steps_a_grid_along_the_orientation() {
    // The orientation turns x onto -z.
    let lines = parse("0 !LDCAD SNAP_CYL [ori=0 0 1 0 1 0 -1 0 0] [grid=2 1 20 0]\n").unwrap();
    assert_eq!(positions(&lines[0]), [[0.0, 0.0, 0.0], [0.0, 0.0, -20.0]]);
}

#[test]
fn reads_includes_and_clears() {
    let lines = parse(
        "0 !LDCAD SNAP_INCL [ref=S\\3003s01.dat] [pos=0 10 0] [scale=1 2 1] [grid=C 3 1 20 0]\n\
         0 !LDCAD SNAP_CLEAR [ID=axleHole]\n\
         0 !LDCAD SNAP_CLEAR\n",
    )
    .unwrap();
    let Meta::Include { key, scale, .. } = &lines[0] else {
        panic!("{:?} is not an include", lines[0]);
    };
    assert_eq!((key.as_str(), *scale), ("s/3003s01.dat", [1.0, 2.0, 1.0]));
    assert_eq!(
        positions(&lines[0]),
        [[-20.0, 10.0, 0.0], [0.0, 10.0, 0.0], [20.0, 10.0, 0.0]]
    );
    assert_eq!(
        lines[1..],
        [
            Meta::Clear {
                id: Some("axleHole".to_owned())
            },
            Meta::Clear { id: None }
        ]
    );
}

#[test]
fn reads_every_snap_kind_and_leaves_out_other_lines() {
    let lines = parse(
        "0 !LDCAD MIRROR_INFO [baseFlip=Z] [counterPart=self]\n\
         0 //!LDCAD SNAP_CYL [gender=F]\n\
         0 !LDCAD SNAP_CLP [radius=4] [length=8]\n\
         0 !LDCAD SNAP_FGR [group=lckHng] [seq=4.5 8 4.5]\n\
         0 !LDCAD SNAP_GEN [group=plug] [bounding=box 12.5 16.5 8]\n\
         1 16 0 0 0 1 0 0 0 1 0 0 0 1 stud.dat\n",
    )
    .unwrap();
    let kinds: Vec<&str> = lines
        .iter()
        .map(|meta| match meta {
            Meta::Snap { kind, placements, .. } => {
                assert_eq!(
                    placements,
                    &[Placement {
                        orientation: IDENTITY,
                        position: [0.0; 3]
                    }]
                );
                kind.as_str()
            }
            _ => panic!("{meta:?} is not a snap"),
        })
        .collect();
    assert_eq!(kinds, ["clp", "fgr", "gen"]);
}

#[test]
fn refuses_values_that_do_not_read_naming_the_line() {
    for (line, words) in [
        ("0 !LDCAD SNAP_CYL [pos=0 0]", "`pos` needs 3 numbers"),
        (
            "0 !LDCAD SNAP_CYL [ori=1 0 0 0 1 0 0 0 x]",
            "`x` in `ori` is not a number",
        ),
        ("0 !LDCAD SNAP_CYL [pos=0 inf 0]", "is not a finite number"),
        ("0 !LDCAD SNAP_CYL [gender=M", "a [ is not closed"),
        ("0 !LDCAD SNAP_CYL gender=M", "is not a [name=value] pair"),
        (
            "0 !LDCAD SNAP_CYL [grid=C 2 0 20 20]",
            "needs whole counts of at least 1",
        ),
        ("0 !LDCAD SNAP_CYL [grid=2 2 20]", "needs two counts and two steps"),
        ("0 !LDCAD SNAP_CYL [grid=101 100 20 20]", "at most 10000 positions"),
        ("0 !LDCAD SNAP_INCL [pos=0 0 0]", "a SNAP_INCL line needs a ref"),
    ] {
        let error = format!("{:#}", parse(&format!("0 Test\n{line}\n")).unwrap_err());
        assert!(error.starts_with("line 2: "), "{line}: {error}");
        assert!(error.contains(words), "{line}: {error}");
    }
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test meta
```

Expected: does not build: the crate has no `connections` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/lib.rs
<<<<<<< find
pub mod ldraw;
=======
pub mod connections;
pub mod ldraw;
>>>>>>> replace
```

```rust path=src/connections.rs
//! Connection points: each part's points from the LDCad Shadow Library, gathered through every file
//! the part references, checked against its shape and written apart from the shapes (OUT-4, OUT-7,
//! OUT-2a, CHK-4, CHK-4a).

pub mod meta;
```

```rust path=src/connections/meta.rs
//! The Shadow Library's `!LDCAD` lines that give connection points: a snap, an include of another
//! Shadow Library file, and a clear. Everything read is untrusted data.

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail};

use crate::ldraw::file::Point;
use crate::ldraw::library::Library;

/// A 3x3 matrix, row by row, in the order LDraw writes a rotation.
pub type Matrix = [f64; 9];

/// The matrix that turns nothing.
pub const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// The most positions one grid may give. The largest grid in the Shadow Library is a 48 x 48
/// baseplate's, 2,304 positions.
pub const GRID_LIMIT: usize = 10_000;

/// Where a line puts what it gives: its `pos` and `ori`, moved to one position of its grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// The orientation, the line's `ori`.
    pub orientation: Matrix,
    /// The position: the line's `pos`, plus the grid position along the orientation's x and z.
    pub position: Point,
}

/// One connection line of a Shadow Library file.
#[derive(Clone, Debug, PartialEq)]
pub enum Meta {
    /// A `SNAP_CYL`, `SNAP_CLP`, `SNAP_FGR`, `SNAP_GEN` or any other `SNAP_` line that gives points.
    Snap {
        /// The kind: the meta's name after `SNAP_`, in lower case, such as `cyl`.
        kind: String,
        /// Every value but `pos`, `ori` and `grid`, by its name in lower case, its text as written.
        values: BTreeMap<String, String>,
        /// One placement for each point the line gives.
        placements: Vec<Placement>,
    },
    /// A `SNAP_INCL` line: the connection lines of another Shadow Library file, at each placement.
    Include {
        /// The file's key in the Shadow Library.
        key: String,
        /// The `scale` vector, `1 1 1` when the line has none.
        scale: Point,
        /// One placement for each copy of the file's lines.
        placements: Vec<Placement>,
    },
    /// A `SNAP_CLEAR` line: drops the points gathered so far, all of them or those with this `id`.
    Clear {
        /// The `id` to drop, or `None` to drop every point.
        id: Option<String>,
    },
}

/// The connection lines of a Shadow Library file, in order. Other `!LDCAD` lines, such as
/// `MIRROR_INFO`, and every other line are left out.
///
/// # Errors
///
/// Fails on a connection line whose values do not read, naming the line's number: a value not in
/// `[name=value]` form, a `pos`, `ori`, `scale` or `grid` that is not the numbers it needs, a grid of
/// more than `GRID_LIMIT` positions, or a `SNAP_INCL` with no `ref`.
pub fn parse(text: &str) -> Result<Vec<Meta>> {
    let mut found = Vec::new();
    for (index, line) in text.split('\n').map(str::trim).enumerate() {
        if let Some(meta) = parse_line(line).with_context(|| format!("line {}", index + 1))? {
            found.push(meta);
        }
    }
    Ok(found)
}

fn parse_line(line: &str) -> Result<Option<Meta>> {
    let Some(rest) = line.strip_prefix('0') else {
        return Ok(None);
    };
    let Some(rest) = rest.trim_start().strip_prefix("!LDCAD") else {
        return Ok(None);
    };
    let rest = rest.trim_start();
    let (name, rest) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let Some(kind) = name
        .to_ascii_uppercase()
        .strip_prefix("SNAP_")
        .map(str::to_ascii_lowercase)
    else {
        return Ok(None);
    };
    let mut values = read_values(rest)?;
    Ok(Some(match kind.as_str() {
        "clear" => Meta::Clear {
            id: values.remove("id").filter(|id| !id.is_empty()),
        },
        "incl" => {
            let Some(reference) = values.get("ref") else {
                bail!("a SNAP_INCL line needs a ref");
            };
            Meta::Include {
                key: Library::key(reference),
                scale: match values.get("scale") {
                    Some(text) => numbers::<3>(text, "scale")?,
                    None => [1.0; 3],
                },
                placements: placements(&values)?,
            }
        }
        _ => {
            let placements = placements(&values)?;
            for name in ["pos", "ori", "grid"] {
                values.remove(name);
            }
            Meta::Snap {
                kind,
                values,
                placements,
            }
        }
    }))
}

/// A line's `[name=value]` pairs, names in lower case. A later pair of the same name wins.
fn read_values(text: &str) -> Result<BTreeMap<String, String>> {
    let mut values = BTreeMap::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let Some(open) = rest.strip_prefix('[') else {
            bail!("`{rest}` is not a [name=value] pair");
        };
        let Some((pair, after)) = open.split_once(']') else {
            bail!("a [ is not closed");
        };
        let Some((name, value)) = pair.split_once('=') else {
            bail!("`[{pair}]` has no =");
        };
        values.insert(name.trim().to_ascii_lowercase(), value.trim().to_owned());
        rest = after.trim_start();
    }
    Ok(values)
}

fn placements(values: &BTreeMap<String, String>) -> Result<Vec<Placement>> {
    let position = match values.get("pos") {
        Some(text) => numbers::<3>(text, "pos")?,
        None => [0.0; 3],
    };
    let orientation = match values.get("ori") {
        Some(text) => numbers::<9>(text, "ori")?,
        None => IDENTITY,
    };
    let Some(grid) = values.get("grid") else {
        return Ok(vec![Placement { orientation, position }]);
    };
    Ok(grid_offsets(grid)?
        .iter()
        .map(|offset| {
            let step = turn(&orientation, offset);
            Placement {
                orientation,
                position: [position[0] + step[0], position[1] + step[1], position[2] + step[2]],
            }
        })
        .collect())
}

/// A grid's offsets, x slowest and z fastest. A grid is two counts and two steps, x then z, as in
/// `C 2 C 2 20 20`, or three of each, x, y then z, as in `1 3 1 0 62 0`. An axis marked `C` is
/// centered on the position; any other starts at it.
fn grid_offsets(text: &str) -> Result<Vec<Point>> {
    let mut words = Vec::new();
    let mut marked = false;
    for word in text.split_whitespace() {
        if word.eq_ignore_ascii_case("c") {
            marked = true;
        } else {
            words.push((marked, word));
            marked = false;
        }
    }
    let axes: &[usize] = match words.len() {
        4 => &[0, 2],
        6 => &[0, 1, 2],
        _ => bail!("grid `{text}` needs two counts and two steps, or three of each"),
    };
    let (counts, steps) = words.split_at(axes.len());
    let mut offsets = vec![[0.0; 3]];
    for (&axis, (&(centered, count), &(_, step))) in axes.iter().zip(counts.iter().zip(steps)) {
        let count: u32 = count
            .parse()
            .ok()
            .filter(|count| *count >= 1 && offsets.len().saturating_mul(*count as usize) <= GRID_LIMIT)
            .with_context(|| {
                format!("grid `{text}` needs whole counts of at least 1, giving at most {GRID_LIMIT} positions")
            })?;
        let step = numbers::<1>(step, "grid")?[0];
        let start = if centered {
            -f64::from(count - 1) * step / 2.0
        } else {
            0.0
        };
        offsets = offsets
            .iter()
            .flat_map(|offset| {
                (0..count).map(move |index| {
                    let mut next = *offset;
                    next[axis] = start + f64::from(index) * step;
                    next
                })
            })
            .collect();
    }
    Ok(offsets)
}

/// Exactly `N` finite numbers, for the value named `name`.
fn numbers<const N: usize>(text: &str, name: &str) -> Result<[f64; N]> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.len() != N {
        bail!("`{name}` needs {N} numbers, `{text}` has {}", words.len());
    }
    let mut out = [0.0; N];
    for (slot, word) in out.iter_mut().zip(words) {
        let value: f64 = word
            .parse()
            .with_context(|| format!("`{word}` in `{name}` is not a number"))?;
        if !value.is_finite() {
            bail!("`{word}` in `{name}` is not a finite number");
        }
        *slot = value;
    }
    Ok(out)
}

/// The matrix applied to a vector.
#[must_use]
pub fn turn(matrix: &Matrix, vector: &Point) -> Point {
    let row = |r: usize| matrix[3 * r] * vector[0] + matrix[3 * r + 1] * vector[1] + matrix[3 * r + 2] * vector[2];
    [row(0), row(1), row(2)]
}

/// The product `a b`: `b` applied first.
#[must_use]
pub fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    let mut out = [0.0; 9];
    for r in 0..3 {
        for c in 0..3 {
            out[3 * r + c] = (0..3).map(|k| a[3 * r + k] * b[3 * k + c]).sum();
        }
    }
    out
}
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test meta
```

Expected: 7 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/meta.rs src/lib.rs src/connections.rs src/connections/meta.rs
git commit -m "feat(connections): read the shadow library's connection lines"
```

Expected: one commit.

### Task 2: Gather a part's points through its references

**Implements:** OUT-4

**Test:** `cargo test --locked --test inherit`

**Files:** `tests/inherit.rs`, `src/connections.rs`, `src/connections/inherit.rs`, `.cspell/brick-part-data.txt`

**Interfaces:**
- Consumes: `connections::meta` from Task 1; `ldraw::library::Library` and `ldraw::file::{Line, Point}` from plan 2.
- Produces: `connections::inherit::{Connection, Inheritance}`: `Inheritance::new(&Library, &Library)` over an LDraw library and a Shadow Library, and `points(&str) -> Result<Arc<Vec<Connection>>>` for a file's key, each `Connection { kind, position, orientation, values }` in the file's own coordinates.

- [ ] **Step 1: Write the failing test**

```rust path=tests/inherit.rs
//! OUT-4 and CNV-4: a part's connection points are its own Shadow Library file's, its includes', and
//! those of every file its LDraw references reach, placed by each reference, with the clear,
//! mirror and scale rules applied.

use std::path::Path;

use brick_part_data::connections::inherit::{Connection, Inheritance};
use brick_part_data::ldraw::library::Library;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";
const STUD: &str = "0 !LDCAD SNAP_CYL [id=studC] [gender=M] [secs=R 6 4]\n";

/// Writes an LDraw library under `ldraw` and a Shadow Library under `shadow`, and opens both.
fn libraries(dir: &Path, ldraw: &[(&str, &str)], shadow: &[(&str, &str)]) -> (Library, Library) {
    let prefixed = |root: &str, files: &[(&str, &str)]| -> Vec<(String, String)> {
        files
            .iter()
            .map(|(path, text)| (format!("{root}/{path}"), (*text).to_owned()))
            .collect()
    };
    let files: Vec<(String, String)> = prefixed("ldraw", ldraw)
        .into_iter()
        .chain(prefixed("shadow", shadow))
        .chain([("shadow/parts/.keep".to_owned(), String::new())])
        .collect();
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    write_files(dir, &borrowed);
    (
        Library::open(&dir.join("ldraw")).unwrap(),
        Library::open(&dir.join("shadow")).unwrap(),
    )
}

fn positions(points: &[Connection]) -> Vec<[f64; 3]> {
    points.iter().map(|point| point.position).collect()
}

#[test]
fn places_a_referenced_files_points_by_the_reference() {
    let dir = tempfile::tempdir().unwrap();
    // A quarter turn about y, then moved 10 along x.
    let part = "0 Part\n1 16 10 0 0 0 0 1 0 1 0 -1 0 0 STUD.DAT\n";
    let stud = "0 Stud\n0 !LDCAD SNAP_CYL [gender=F] [pos=0 0 0]\n";
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", part), ("p/stud.dat", "0 Stud\n")],
        &[(
            "p/stud.dat",
            &format!("{stud}0 !LDCAD SNAP_CYL [gender=M] [pos=1 0 0]\n"),
        )],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(positions(&points), [[10.0, 0.0, 0.0], [10.0, 0.0, -1.0]]);
    assert_eq!(points[1].orientation, [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0]);
    assert_eq!(points[1].kind, "cyl");
    assert_eq!(points[1].values["gender"], "M");
}

#[test]
fn adds_the_parts_own_lines_after_what_it_inherits() {
    let dir = tempfile::tempdir().unwrap();
    let part = format!("0 Part\n1 16 0 0 0 {IDENTITY} stud.dat\n");
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", &part), ("p/stud.dat", "0 Stud\n")],
        &[
            ("p/stud.dat", STUD),
            (
                "parts/part.dat",
                "0 !LDCAD SNAP_CYL [gender=F] [pos=0 24 0] [grid=2 1 20 0]\n",
            ),
        ],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(
        positions(&points),
        [[0.0, 0.0, 0.0], [0.0, 24.0, 0.0], [20.0, 24.0, 0.0]]
    );
}

#[test]
fn includes_another_files_lines_at_each_placement_but_not_its_includes() {
    let dir = tempfile::tempdir().unwrap();
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", "0 Part\n"), ("parts/s/sub.dat", "0 Sub\n")],
        &[
            (
                "parts/part.dat",
                "0 !LDCAD SNAP_INCL [ref=s\\SUB.dat] [pos=0 10 0] [grid=2 1 20 0]\n",
            ),
            (
                "parts/s/sub.dat",
                "0 !LDCAD SNAP_CYL [gender=F] [pos=1 0 0]\n0 !LDCAD SNAP_INCL [ref=deeper.dat]\n",
            ),
            ("parts/deeper.dat", "0 !LDCAD SNAP_CYL [gender=M]\n"),
        ],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(positions(&points), [[1.0, 10.0, 0.0], [21.0, 10.0, 0.0]]);
}

#[test]
fn scales_an_include_by_its_scale() {
    let dir = tempfile::tempdir().unwrap();
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", "0 Part\n")],
        &[
            ("parts/part.dat", "0 !LDCAD SNAP_INCL [ref=sub.dat] [scale=1 2 1]\n"),
            ("parts/sub.dat", "0 !LDCAD SNAP_CYL [pos=0 -4 0]\n"),
        ],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(positions(&points), [[0.0, -8.0, 0.0]]);
    assert_eq!(points[0].orientation, [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn clears_what_was_gathered_so_far_all_of_it_or_by_id() {
    let dir = tempfile::tempdir().unwrap();
    let part = format!("0 Part\n1 16 0 0 0 {IDENTITY} stud.dat\n1 16 0 0 0 {IDENTITY} hole.dat\n");
    let (library, shadow) = libraries(
        dir.path(),
        &[
            ("parts/part.dat", &part),
            ("parts/cleared.dat", &part),
            ("p/stud.dat", "0 Stud\n"),
            ("p/hole.dat", "0 Hole\n"),
        ],
        &[
            ("p/stud.dat", STUD),
            ("p/hole.dat", "0 !LDCAD SNAP_CYL [id=hole] [gender=F] [pos=0 8 0]\n"),
            (
                "parts/part.dat",
                "0 !LDCAD SNAP_CYL [id=HOLE] [pos=0 30 0]\n0 !LDCAD SNAP_CLEAR [ID=Hole]\n",
            ),
            (
                "parts/cleared.dat",
                "0 !LDCAD SNAP_CLEAR\n0 !LDCAD SNAP_CYL [pos=0 40 0]\n",
            ),
        ],
    );
    let inheritance = Inheritance::new(&library, &shadow);
    assert_eq!(positions(&inheritance.points("part.dat").unwrap()), [[0.0, 0.0, 0.0]]);
    assert_eq!(
        positions(&inheritance.points("cleared.dat").unwrap()),
        [[0.0, 40.0, 0.0]]
    );
}

#[test]
fn an_included_clear_clears_the_including_files_points() {
    let dir = tempfile::tempdir().unwrap();
    let part = format!("0 Part\n1 16 0 0 0 {IDENTITY} stud.dat\n");
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", &part), ("p/stud.dat", "0 Stud\n")],
        &[
            ("p/stud.dat", STUD),
            ("parts/part.dat", "0 !LDCAD SNAP_INCL [ref=pin.dat]\n"),
            ("parts/pin.dat", "0 !LDCAD SNAP_CLEAR\n0 !LDCAD SNAP_CYL [pos=0 5 0]\n"),
        ],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(positions(&points), [[0.0, 5.0, 0.0]]);
}

#[test]
fn corrects_or_drops_points_through_a_mirrored_reference() {
    let dir = tempfile::tempdir().unwrap();
    let part = "0 Part\n1 16 0 0 0 -1 0 0 0 1 0 0 0 1 sub.dat\n";
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", part), ("parts/sub.dat", "0 Sub\n")],
        &[(
            "parts/sub.dat",
            "0 !LDCAD SNAP_CYL [pos=4 0 0]\n\
             0 !LDCAD SNAP_CYL [pos=5 0 0] [mirror=none]\n\
             0 !LDCAD SNAP_CYL [pos=6 0 0] [mirror=corZ]\n\
             0 !LDCAD SNAP_CLP [pos=7 0 0]\n\
             0 !LDCAD SNAP_GEN [pos=8 0 0] [mirror=cor]\n",
        )],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    assert_eq!(
        positions(&points),
        [[-4.0, 0.0, 0.0], [-6.0, 0.0, 0.0], [-8.0, 0.0, 0.0]]
    );
    let orientations: Vec<[f64; 9]> = points.iter().map(|point| point.orientation).collect();
    assert_eq!(
        orientations,
        [
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0],
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        ]
    );
}

#[test]
fn keeps_points_through_a_scaled_reference_only_as_their_scale_allows() {
    let dir = tempfile::tempdir().unwrap();
    let part = "0 Part\n\
        1 16 0 0 0 1 0 0 0 2 0 0 0 1 sub.dat\n\
        1 16 0 0 0 2 0 0 0 1 0 0 0 2 sub.dat\n\
        1 16 0 0 0 2 0 0 0 1 0 0 0 1 sub.dat\n";
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", part), ("parts/sub.dat", "0 Sub\n")],
        &[(
            "parts/sub.dat",
            "0 !LDCAD SNAP_CYL [id=plain]\n\
             0 !LDCAD SNAP_CYL [id=y] [scale=YOnly]\n\
             0 !LDCAD SNAP_CYL [id=r] [scale=ROnly]\n\
             0 !LDCAD SNAP_CYL [id=both] [scale=YandR]\n",
        )],
    );
    let points = Inheritance::new(&library, &shadow).points("part.dat").unwrap();
    let ids: Vec<&str> = points.iter().map(|point| point.values["id"].as_str()).collect();
    // Stretched along y; then along x and z alike; then along x alone, which no scale allows.
    assert_eq!(ids, ["y", "both", "r", "both"]);
}

#[test]
fn fails_on_a_reference_loop_or_a_missing_include() {
    let dir = tempfile::tempdir().unwrap();
    let (library, shadow) = libraries(
        dir.path(),
        &[
            ("parts/loop.dat", &format!("0 Loop\n1 16 0 0 0 {IDENTITY} s/a.dat\n")),
            ("parts/s/a.dat", &format!("0 A\n1 16 0 0 0 {IDENTITY} s/a.dat\n")),
            ("parts/part.dat", "0 Part\n"),
        ],
        &[("parts/part.dat", "0 !LDCAD SNAP_INCL [ref=gone.dat]\n")],
    );
    let inheritance = Inheritance::new(&library, &shadow);
    let error = format!("{:#}", inheritance.points("loop.dat").unwrap_err());
    assert_eq!(error, "a reference loop: s/a.dat -> s/a.dat");
    let error = format!("{:#}", inheritance.points("part.dat").unwrap_err());
    assert_eq!(error, "SNAP_INCL names gone.dat, which is not in the Shadow Library");
}

#[test]
fn names_the_shadow_file_and_line_that_does_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let (library, shadow) = libraries(
        dir.path(),
        &[("parts/part.dat", "0 Part\n")],
        &[("parts/part.dat", "0 Part\n0 !LDCAD SNAP_CYL [pos=0 0]\n")],
    );
    let error = format!(
        "{:#}",
        Inheritance::new(&library, &shadow).points("part.dat").unwrap_err()
    );
    assert_eq!(
        error,
        "reading the Shadow Library's part.dat: line 2: `pos` needs 3 numbers, `0 0` has 2"
    );
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test inherit
```

Expected: does not build: `connections` has no `inherit` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/connections.rs
<<<<<<< find
pub mod meta;
=======
pub mod inherit;
pub mod meta;
>>>>>>> replace
```

```rust path=src/connections/inherit.rs
//! Inheritance: a file's connection points are those of every file it references, each placed by its
//! reference, followed by its own Shadow Library file's lines in order (OUT-4). A snap's `mirror` and
//! `scale` values say whether it passes through a mirrored or scaled reference, as LDCad's meta
//! documentation gives them.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, PoisonError, RwLock};

use anyhow::{Context, Result, bail};

use crate::connections::meta::{self, IDENTITY, Matrix, Meta, multiply, turn};
use crate::ldraw::file::{Line, Point};
use crate::ldraw::library::Library;

/// How far a length may be from another and still count as the same, relative to it.
const SAME_LENGTH: f64 = 1e-6;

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
}

/// Gathers the connection points of the parts of one LDraw library from one Shadow Library. Every
/// file's points are kept once gathered, in one cache all threads share.
#[derive(Debug)]
pub struct Inheritance<'a> {
    library: &'a Library,
    shadow: &'a Library,
    cache: RwLock<HashMap<String, Arc<Vec<Connection>>>>,
}

impl<'a> Inheritance<'a> {
    /// Gathers points from `library`'s files and `shadow`'s, its cache empty.
    #[must_use]
    pub fn new(library: &'a Library, shadow: &'a Library) -> Self {
        Self {
            library,
            shadow,
            cache: RwLock::new(HashMap::new()),
        }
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
        self.points_in(key, &mut Vec::new())
    }

    fn points_in(&self, key: &str, chain: &mut Vec<String>) -> Result<Arc<Vec<Connection>>> {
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
        let mut out = Vec::new();
        chain.push(key.to_owned());
        for line in &file.lines {
            if let Line::Reference {
                position,
                rotation,
                file,
                ..
            } = line
            {
                let child = self.points_in(&Library::key(file), chain)?;
                out.extend(child.iter().filter_map(|point| through(point, rotation, position)));
            }
        }
        chain.pop();
        if self.shadow.contains(key) {
            let lines = self.shadow_file(key)?;
            self.apply(&lines, &mut out, &IDENTITY, &[0.0; 3], true)?;
        }
        let out = Arc::new(out);
        self.cache
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key.to_owned(), Arc::clone(&out));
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
                })),
                Meta::Clear { id } => out.retain(|point| match id {
                    None => false,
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
/// `cyl` point that gives none, and `none` for any other. Through a reference that scales the point's
/// axes, it is kept only as its `scale` allows: `YOnly` when only its y axis is scaled, `ROnly` when
/// its x and z axes are scaled alike and y is not, `YandR` when x and z are scaled alike, and never
/// for `none`, the default, or any other value.
fn through(point: &Connection, rotation: &Matrix, position: &Point) -> Option<Connection> {
    let mut orientation = multiply(rotation, &point.orientation);
    let before = lengths(&point.orientation);
    let after = lengths(&orientation);
    let scaled = [0, 1, 2].map(|axis| (after[axis] - before[axis]).abs() > SAME_LENGTH * before[axis].max(1.0));
    if scaled.contains(&true) {
        let alike = (after[0] - after[2]).abs() <= SAME_LENGTH * after[0].max(1.0);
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
    if determinant(rotation) < 0.0 {
        let default = if point.kind == "cyl" { "cor" } else { "none" };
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
    })
}

/// The lengths of a matrix's columns: how long it makes each axis.
fn lengths(matrix: &Matrix) -> [f64; 3] {
    [0, 1, 2].map(|c| {
        (0..3)
            .map(|r| matrix[3 * r + c] * matrix[3 * r + c])
            .sum::<f64>()
            .sqrt()
    })
}

fn determinant(r: &Matrix) -> f64 {
    r[0] * (r[4] * r[8] - r[5] * r[7]) - r[1] * (r[3] * r[8] - r[5] * r[6]) + r[2] * (r[3] * r[7] - r[4] * r[6])
}

fn add(a: &Point, b: &Point) -> Point {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
```

LDCad's `scale` and `mirror` values, which cspell splits at their capitals, go in the word list:

```text edit path=.cspell/brick-part-data.txt
<<<<<<< find
clippy
cyli
=======
clippy
corz
cyli
>>>>>>> replace
<<<<<<< find
rebrickable
rrggbb
=======
rebrickable
ronly
rrggbb
>>>>>>> replace
<<<<<<< find
usize
writeln
=======
usize
writeln
yand
yandr
yonly
>>>>>>> replace
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test inherit
```

Expected: 10 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/inherit.rs src/connections.rs src/connections/inherit.rs .cspell/brick-part-data.txt
git commit -m "feat(connections): gather points through every referenced file"
```

Expected: one commit.

### Task 3: Check that points lie on their parts

**Implements:** CHK-4

**Test:** `cargo test --locked --test on_part`

**Files:** `tests/on_part.rs`, `src/connections.rs`, `src/connections/check.rs`

**Interfaces:**
- Consumes: `ldraw::resolve::Triangle` and `ldraw::file::Point` from plan 2.
- Produces: `connections::check::{BOX_MARGIN, SURFACE_DISTANCE, OffPart, off_part}`: `off_part(&[Triangle], &[Point]) -> Vec<OffPart>` gives each point, by its place in the list, that is outside the grown bounding box or too far from every triangle, with the reason.

- [ ] **Step 1: Write the failing test**

```rust path=tests/on_part.rs
//! CHK-4: connection points lie on their parts: inside the bounding box grown by 1 LDU, and within
//! 8 LDU of the surface.

use brick_part_data::connections::check::{OffPart, off_part};
use brick_part_data::ldraw::resolve::Triangle;

/// A 40 by 40 LDU square at y = 0, as two triangles.
fn square() -> Vec<Triangle> {
    let corners = [
        [-20.0, 0.0, -20.0],
        [20.0, 0.0, -20.0],
        [20.0, 0.0, 20.0],
        [-20.0, 0.0, 20.0],
    ];
    vec![
        Triangle {
            color: 16,
            corners: [corners[0], corners[1], corners[2]],
        },
        Triangle {
            color: 16,
            corners: [corners[0], corners[2], corners[3]],
        },
    ]
}

#[test]
fn passes_points_on_the_surface_or_near_it() {
    let points = [[0.0, 0.0, 0.0], [20.0, 0.0, 20.0], [0.0, 1.0, 0.0], [20.5, 0.0, -20.5]];
    assert_eq!(off_part(&square(), &points), []);
}

#[test]
fn reports_points_outside_the_grown_box() {
    let points = [[0.0, 1.5, 0.0], [21.5, 0.0, 0.0], [0.0, -1.0, 0.0]];
    assert_eq!(
        off_part(&square(), &points),
        [0, 1].map(|point| OffPart {
            point,
            reason: "outside the part's bounding box grown by 1 LDU".to_owned()
        })
    );
}

#[test]
fn passes_a_point_8_ldu_from_the_surface_and_reports_one_further() {
    // The square and a wall along its back edge, 24 LDU high, so the box reaches y = 24.
    let mut triangles = square();
    triangles.push(Triangle {
        color: 16,
        corners: [[-20.0, 0.0, -20.0], [-20.0, 24.0, -20.0], [20.0, 24.0, -20.0]],
    });
    let points = [[0.0, 8.0, 0.0], [0.0, 9.0, 0.0], [0.0, 24.0, 20.0]];
    assert_eq!(
        off_part(&triangles, &points),
        [1, 2].map(|point| OffPart {
            point,
            reason: "more than 8 LDU from the part's surface".to_owned()
        })
    );
}

#[test]
fn reports_every_point_of_a_part_with_no_triangles() {
    assert_eq!(
        off_part(&[], &[[0.0; 3]]),
        [OffPart {
            point: 0,
            reason: "the part has no triangles".to_owned()
        }]
    );
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test on_part
```

Expected: does not build: `connections` has no `check` module.

- [ ] **Step 3: Write the code**

```rust edit path=src/connections.rs
<<<<<<< find
pub mod inherit;
=======
pub mod check;
pub mod inherit;
>>>>>>> replace
```

```rust path=src/connections/check.rs
//! CHK-4: connection points lie on their parts. A point that fails is reported, never withheld.

use std::collections::HashMap;

use serde::Serialize;

use crate::ldraw::file::Point;
use crate::ldraw::resolve::Triangle;

/// How far past the part's bounding box a point may be, in LDU (CHK-4).
pub const BOX_MARGIN: f64 = 1.0;

/// How far from the part's surface a point may be, in LDU (CHK-4).
pub const SURFACE_DISTANCE: f64 = 8.0;

/// A point that is not on its part: its place in the part's list, from 0, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OffPart {
    /// The point's place in the part's list.
    pub point: usize,
    /// Why it is off the part.
    pub reason: String,
}

/// The points, by their positions, that are not on the part the triangles draw: each must be inside
/// the triangles' bounding box grown by `BOX_MARGIN`, and within `SURFACE_DISTANCE` of a triangle.
#[must_use]
pub fn off_part(triangles: &[Triangle], positions: &[Point]) -> Vec<OffPart> {
    let off = |point: usize, reason: &str| OffPart {
        point,
        reason: reason.to_owned(),
    };
    let Some((low, high)) = bounds(triangles) else {
        return (0..positions.len())
            .map(|point| off(point, "the part has no triangles"))
            .collect();
    };
    let cells = Cells::new(triangles);
    let mut found = Vec::new();
    for (index, p) in positions.iter().enumerate() {
        if (0..3).any(|axis| p[axis] < low[axis] - BOX_MARGIN || p[axis] > high[axis] + BOX_MARGIN) {
            found.push(off(index, "outside the part's bounding box grown by 1 LDU"));
        } else if !cells.near(triangles, p) {
            found.push(off(index, "more than 8 LDU from the part's surface"));
        }
    }
    found
}

fn bounds(triangles: &[Triangle]) -> Option<(Point, Point)> {
    let mut corners = triangles.iter().flat_map(|triangle| triangle.corners);
    let first = corners.next()?;
    Some(corners.fold((first, first), |(low, high), corner| {
        (
            [0, 1, 2].map(|axis| low[axis].min(corner[axis])),
            [0, 1, 2].map(|axis| high[axis].max(corner[axis])),
        )
    }))
}

/// The triangles by the cubes of side `SURFACE_DISTANCE` they come within `SURFACE_DISTANCE` of, so a
/// point is tested only against the triangles of its own cube.
struct Cells(HashMap<[i64; 3], Vec<usize>>);

impl Cells {
    fn new(triangles: &[Triangle]) -> Self {
        let mut cells: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        for (index, triangle) in triangles.iter().enumerate() {
            let (low, high) = bounds(std::slice::from_ref(triangle)).expect("a triangle has corners");
            let from = low.map(|value| cell(value - SURFACE_DISTANCE));
            let to = high.map(|value| cell(value + SURFACE_DISTANCE));
            for x in from[0]..=to[0] {
                for y in from[1]..=to[1] {
                    for z in from[2]..=to[2] {
                        cells.entry([x, y, z]).or_default().push(index);
                    }
                }
            }
        }
        Self(cells)
    }

    fn near(&self, triangles: &[Triangle], point: &Point) -> bool {
        self.0.get(&point.map(cell)).is_some_and(|indices| {
            indices
                .iter()
                .any(|&index| distance_squared(point, &triangles[index].corners) <= SURFACE_DISTANCE * SURFACE_DISTANCE)
        })
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a part's coordinates are far inside i64's range"
)]
fn cell(value: f64) -> i64 {
    (value / SURFACE_DISTANCE).floor() as i64
}

/// The squared distance from a point to the nearest point of a triangle.
fn distance_squared(point: &Point, [a, b, c]: &[Point; 3]) -> f64 {
    let sub = |u: &Point, v: &Point| [u[0] - v[0], u[1] - v[1], u[2] - v[2]];
    let dot = |u: &Point, v: &Point| u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
    let at = |s: f64, u: &Point, t: f64, v: &Point| {
        [
            a[0] + s * u[0] + t * v[0],
            a[1] + s * u[1] + t * v[1],
            a[2] + s * u[2] + t * v[2],
        ]
    };
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(point, a));
    let (d1, d2) = (dot(&ab, &ap), dot(&ac, &ap));
    let nearest = if d1 <= 0.0 && d2 <= 0.0 {
        *a
    } else {
        let bp = sub(point, b);
        let (d3, d4) = (dot(&ab, &bp), dot(&ac, &bp));
        let cp = sub(point, c);
        let (d5, d6) = (dot(&ab, &cp), dot(&ac, &cp));
        let vc = d1 * d4 - d3 * d2;
        let vb = d5 * d2 - d1 * d6;
        let va = d3 * d6 - d5 * d4;
        if d3 >= 0.0 && d4 <= d3 {
            *b
        } else if d6 >= 0.0 && d5 <= d6 {
            *c
        } else if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
            at(d1 / (d1 - d3), &ab, 0.0, &ac)
        } else if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
            at(0.0, &ab, d2 / (d2 - d6), &ac)
        } else if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
            let share = (d4 - d3) / ((d4 - d3) + (d5 - d6));
            let bc = sub(c, b);
            [b[0] + share * bc[0], b[1] + share * bc[1], b[2] + share * bc[2]]
        } else {
            let sum = va + vb + vc;
            if sum == 0.0 {
                *a
            } else {
                at(vb / sum, &ab, vc / sum, &ac)
            }
        }
    };
    let gap = sub(point, &nearest);
    dot(&gap, &gap)
}
```

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test on_part
```

Expected: 4 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/on_part.rs src/connections.rs src/connections/check.rs
git commit -m "feat(connections): report points that are not on their part"
```

Expected: one commit.

### Task 4: Write every part's points with the connections command

**Implements:** OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a

**Test:** `cargo test --locked --test connections`

**Files:** `tests/connections.rs`, `src/connections.rs`, `src/connections/convert.rs`, `src/sources/pins.rs`, `src/main.rs`, `README.md`

**Interfaces:**
- Consumes: Tasks 1 to 3; `shapes::convert::keys_for`, `ldraw::resolve::Resolver`, `ldraw::file::Header` and `sources::pins::{read_pins, sha256_bytes}` from plans 1 and 2.
- Produces: `connections::convert::{CONNECTIONS_FOLDER, LIST_FILE, NO_POINTS, PartConnections, Connections, Written, unique, content_checksum, convert, write_list}`, `sources::pins::parse_update_name` made public, and the command `brick-part-data connections --ldraw <dir> --shadow <dir> --pins <file> --out <dir> [--part <name>]...`, which writes `<out>/connections/<name>.json` and `<out>/connections.json`, prints `<n> parts with connection points, <m> without; <k> with points off the part, <u> updated after the Shadow Library`, and names each part whose points failed on standard error.

- [ ] **Step 1: Write the failing test**

```rust path=tests/connections.rs
//! OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a and RUN-2: the connections command writes every part's points
//! in a folder of their own, each identical point once, and lists every part with its file, its
//! checks, or why it has none.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const IDENTITY: &str = "1 0 0 0 1 0 0 0 1";

/// An LDraw library and a Shadow Library in `dir`, and a pins file whose Shadow Library covers
/// LDraw's update 2026-08.
fn sources(dir: &Path) {
    let part = |description: &str, update: &str, body: &str| {
        format!(
            "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE {update}\n\
             0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
        )
    };
    let brick = format!("1 16 0 0 0 {IDENTITY} s/brick.dat\n1 16 0 0 0 {IDENTITY} box.dat\n");
    let sockets = "0 !LDCAD SNAP_CYL [gender=F] [secs=R 6 20] [pos=0 24 0] [grid=C 2 1 20 0]\n";
    write_files(
        dir,
        &[
            ("ldraw/parts/3003.dat", &part("Brick  2 x  2", "2026-08", &brick)),
            ("ldraw/parts/3004.dat", &part("Brick  1 x  2", "2026-10", &brick)),
            ("ldraw/parts/3005.dat", &part("Brick  1 x  1", "2026-08", &brick)),
            ("ldraw/parts/3006.dat", &part("Brick  1 x  1 Plain", "2026-08", &brick)),
            ("ldraw/parts/3007.dat", &part("Brick  2 x  8", "2026-08", &brick)),
            ("ldraw/parts/s/brick.dat", &part("~Brick", "2026-08", "")),
            (
                "ldraw/p/box.dat",
                &part(
                    "Box",
                    "2026-08",
                    "4 16 -20 0 -20 20 0 -20 20 0 20 -20 0 20\n4 16 -20 24 -20 20 24 -20 20 24 20 -20 24 20\n",
                ),
            ),
            ("shadow/parts/s/brick.dat", sockets),
            ("shadow/parts/3003.dat", "0 !LDCAD SNAP_INCL [ref=s\\brick.dat]\n"),
            ("shadow/parts/3004.dat", "0 !LDCAD SNAP_CYL [gender=M] [pos=0 0 0]\n"),
            ("shadow/parts/3005.dat", "0 !LDCAD SNAP_CYL [gender=M] [pos=0 -30 0]\n"),
            ("shadow/parts/3006.dat", "0 !LDCAD SNAP_CLEAR\n"),
            ("shadow/parts/3007.dat", "0 !LDCAD SNAP_CYL [pos=0 0]\n"),
        ],
    );
    let pins = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("sources/pins.json")).unwrap();
    let mut pins: Value = serde_json::from_str(&pins).unwrap();
    pins["shadow"]["covers"] = "2026-08".into();
    fs::write(dir.join("pins.json"), pins.to_string()).unwrap();
}

fn run(dir: &Path, out: &str, threads: &str, extra: &[&str]) -> Output {
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(["connections", "--ldraw", &path("ldraw"), "--shadow", &path("shadow")])
        .args(["--pins", &path("pins.json"), "--out", &path(out)])
        .args(extra)
        .env("RAYON_NUM_THREADS", threads)
        .output()
        .unwrap()
}

fn list(out: &Path) -> Vec<Value> {
    let text = fs::read_to_string(out.join("connections.json")).unwrap();
    serde_json::from_str::<Value>(&text).unwrap()["parts"]
        .as_array()
        .unwrap()
        .clone()
}

fn part<'a>(parts: &'a [Value], name: &str) -> &'a Value {
    parts.iter().find(|part| part["name"] == name).unwrap()
}

#[test]
fn writes_each_parts_points_once_in_their_own_folder_and_lists_every_part() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = run(dir.path(), "out", "4", &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "3 parts with connection points, 2 without; 1 with points off the part, 1 updated after the Shadow Library\n"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr.lines().collect::<Vec<_>>(),
        [
            "3007: no connection points: reading the Shadow Library's 3007.dat: line 1: `pos` needs 3 numbers, `0 0` has 2"
        ]
    );

    let out = dir.path().join("out");
    let parts = list(&out);
    let names: Vec<&str> = parts.iter().map(|part| part["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["3003", "3004", "3005", "3006", "3007"]);

    // The sockets come twice, through the LDraw reference and the include, and are written once.
    let brick = &part(&parts, "3003")["connections"];
    assert_eq!(brick["file"], "connections/3003.json");
    assert_eq!(brick["points"], 2);
    let text = fs::read(out.join("connections/3003.json")).unwrap();
    assert_eq!(brick["sha256"], brick_part_data::sources::pins::sha256_bytes(&text));
    let file: Value = serde_json::from_slice(&text).unwrap();
    assert_eq!(
        file["points"][0],
        serde_json::json!({
            "type": "cyl",
            "position": [-10.0, 24.0, 0.0],
            "orientation": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            "values": { "gender": "F", "secs": "R 6 20" },
        })
    );
    assert!(brick.get("off_part").is_none() && brick.get("updated_after_shadow").is_none());

    assert_eq!(part(&parts, "3004")["connections"]["updated_after_shadow"], "2026-10");
    // 3005's own point comes after the two sockets it inherits.
    assert_eq!(
        part(&parts, "3005")["connections"]["off_part"],
        serde_json::json!([{ "point": 2, "reason": "outside the part's bounding box grown by 1 LDU" }])
    );
    assert_eq!(
        part(&parts, "3006")["missing"],
        "the Shadow Library gives it no connection points"
    );
    assert!(part(&parts, "3006").get("connections").is_none());

    let mut files: Vec<String> = fs::read_dir(out.join("connections"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    assert_eq!(
        files,
        ["3003.json", "3004.json", "3005.json"],
        "the folder holds only point files"
    );
}

#[test]
fn converts_only_the_parts_named() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    let output = run(dir.path(), "out", "1", &["--part", "3004"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let parts = list(&dir.path().join("out"));
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0]["name"], "3004");
}

#[test]
fn gives_the_same_content_checksums_on_any_number_of_threads() {
    let dir = tempfile::tempdir().unwrap();
    sources(dir.path());
    for (out, threads) in [("first", "1"), ("second", "8")] {
        assert!(run(dir.path(), out, threads, &[]).status.success());
    }
    let checksums = |out: &str| {
        list(&dir.path().join(out))
            .iter()
            .map(|part| part["connections"]["content_sha256"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(checksums("first"), checksums("second"));
    assert!(checksums("first")[0].is_string());
}
```

- [ ] **Step 2: Run it to see it fail**

```sh
cargo test --locked --test connections
```

Expected: builds, then 3 failed: the program has no `connections` command, so it exits with an error and writes no list.

- [ ] **Step 3: Write the code**

```rust edit path=src/connections.rs
<<<<<<< find
pub mod check;
=======
pub mod check;
pub mod convert;
>>>>>>> replace
```

```rust path=src/connections/convert.rs
//! Writing connection points: for every part, its points after inheritance, each identical point
//! once, in one file in a folder of their own, checked against the part's shape, and a list of every
//! part with its file or why it has none (OUT-4, OUT-7, OUT-2a, CHK-4, CHK-4a, RUN-2).

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::Serialize;

use crate::connections::check::{OffPart, off_part};
use crate::connections::inherit::{Connection, Inheritance};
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
    /// The points that are not on the part's shape (CHK-4).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub off_part: Vec<OffPart>,
    /// The LDraw update the part's own file was changed in, `YYYY-RR`, when that is later than the
    /// update the Shadow Library covers (CHK-4a).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_after_shadow: Option<String>,
}

/// One point as its file holds it: positions to the nearest 1/64 LDU, orientations to six decimals.
#[derive(Clone, Debug, PartialEq, Serialize)]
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
}

impl Written {
    /// The point, rounded.
    #[must_use]
    pub fn new(point: &Connection) -> Self {
        Self {
            kind: point.kind.clone(),
            position: point.position.map(|value| round(value, 64.0)),
            orientation: point.orientation.map(|value| round(value, 1e6)),
            values: point.values.clone(),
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

/// Gathers the connection points of each part under `keys`, in parallel, writing each part's file to
/// the connections folder in `out`. `covers` is the last LDraw update the Shadow Library covers, as
/// (year, number). A part with no points is kept with the reason (RUN-2).
///
/// # Errors
///
/// Fails when a part's file cannot be read or a file cannot be written.
pub fn convert(
    library: &Library,
    shadow: &Library,
    keys: &[String],
    covers: (u16, u16),
    out: &Path,
) -> Result<Vec<PartConnections>> {
    let folder = out.join(CONNECTIONS_FOLDER);
    fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    let inheritance = Inheritance::new(library, shadow);
    let resolver = Resolver::new(library);
    keys.par_iter()
        .map(|key| convert_part(library, &inheritance, &resolver, key, covers, out))
        .collect()
}

/// Writes the list of parts and their connection points as JSON.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_list(parts: &[PartConnections], out: &Path) -> Result<()> {
    let path = out.join(LIST_FILE);
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "parts": parts }))?;
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

fn convert_part(
    library: &Library,
    inheritance: &Inheritance,
    resolver: &Resolver,
    key: &str,
    covers: (u16, u16),
    out: &Path,
) -> Result<PartConnections> {
    let header = Header::read(&library.text(key)?);
    let mut part = PartConnections {
        name: part_name(key).to_owned(),
        connections: None,
        missing: None,
    };
    let made = (|| -> Result<Option<(String, Connections)>> {
        let gathered = inheritance.points(key)?;
        let points = unique(&gathered);
        if points.is_empty() {
            return Ok(None);
        }
        let triangles = resolver.resolve(key)?;
        let mut text = serde_json::to_string_pretty(&serde_json::json!({ "points": points }))?;
        text.push('\n');
        let connections = Connections {
            file: format!("{CONNECTIONS_FOLDER}/{}.json", part.name),
            sha256: sha256_bytes(text.as_bytes()),
            content_sha256: content_checksum(&points),
            points: points.len(),
            off_part: off_part(
                &triangles.triangles,
                &points.iter().map(|point| point.position).collect::<Vec<_>>(),
            ),
            updated_after_shadow: header
                .update
                .filter(|update| *update > covers)
                .map(|(year, number)| format!("{year}-{number:02}")),
        };
        Ok(Some((text, connections)))
    })();
    match made {
        Ok(Some((text, connections))) => {
            let path = out.join(&connections.file);
            fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
            part.connections = Some(connections);
        }
        Ok(None) => part.missing = Some(NO_POINTS.to_owned()),
        Err(error) => part.missing = Some(format!("{error:#}")),
    }
    Ok(part)
}
```

```rust edit path=src/sources/pins.rs
<<<<<<< find
/// Parses an update name, `YYYY-RR`, as (year, number).
#[must_use]
fn parse_update_name
=======
/// Parses an update name, `YYYY-RR`, as (year, number).
#[must_use]
pub fn parse_update_name
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
use anyhow::{Context, Result};
use brick_part_data::ldraw::library::Library;
=======
use anyhow::{Context, Result};
use brick_part_data::connections::convert::{self as connections_convert, NO_POINTS};
use brick_part_data::ldraw::library::Library;
>>>>>>> replace
<<<<<<< find
        parts: Vec<String>,
    },
}

#[derive(Subcommand)]
enum SourcesCommand {
=======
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
}

#[derive(Subcommand)]
enum SourcesCommand {
>>>>>>> replace
<<<<<<< find
        Command::Shapes { ldraw, out, parts } => shapes(&ldraw, &out, &parts),
    }
}

=======
        Command::Shapes { ldraw, out, parts } => shapes(&ldraw, &out, &parts),
        Command::Connections {
            ldraw,
            shadow,
            pins,
            out,
            parts,
        } => connections(&ldraw, &shadow, &pins, &out, &parts),
    }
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

>>>>>>> replace
```

````markdown edit path=README.md
<<<<<<< find
The converter is being built. So far it keeps an exact copy of every source it reads, and converts
LDraw's plain parts and plain assemblies into GLB shapes, each checked against the LDraw files it
came from. From an unpacked LDraw library, all parts, or one:
=======
The converter is being built. So far it keeps an exact copy of every source it reads, converts
LDraw's plain parts and plain assemblies into GLB shapes, each checked against the LDraw files it
came from, and gathers their connection points from the LDCad Shadow Library. From an unpacked
LDraw library, all parts, or one:
>>>>>>> replace
<<<<<<< find
its shape's checksums and credits, or why it has none.

=======
its shape's checksums and credits, or why it has none.

From an unpacked LDraw library, an unpacked Shadow Library and the pins file, which says which LDraw
update the Shadow Library covers:

```sh
cargo run --release -- connections --ldraw <library>/ldraw --shadow <shadow library> \
  --pins sources/pins.json --out <folder>
```

Each part's points go in `<folder>/connections/<part>.json`, a folder of their own since they are
under the Shadow Library's CC BY-SA 4.0 license. `<folder>/connections.json` lists every part with
its file's checksums, the points that are not on its shape, and whether LDraw changed the part after
the Shadow Library was made, or why it has no points.

>>>>>>> replace
````

- [ ] **Step 4: Run it to see it pass**

```sh
cargo test --locked --test connections
```

Expected: 3 passed.

- [ ] **Step 5: Run the gates**

```sh
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && npm run spell
```

Expected: every command passes.

- [ ] **Step 6: Commit**

```sh
git add tests/connections.rs src/connections.rs src/connections/convert.rs src/sources/pins.rs src/main.rs README.md
git commit -m "feat(connections): write every part's points from the command line"
```

Expected: one commit.

### Task 5: Gather the pinned library's points and look at the demo parts

**Implements:** OUT-4, CHK-4, CHK-4a

**Check:** On the LDraw library and Shadow Library of the pinned sources release, the `connections` command gathers every plain part's and assembly's points. It exits 0 and prints the counts (the planning run: 6,461 parts with connection points, 1,360 without, 382 with points off the part, 284 updated after the Shadow Library), naming no part whose points failed. The owner opens `connections/3003.json`, `3701.json` and `2780.json` and sees the facts CHK-5 will check in plan 6: 3003 has four `M` studs at y = 0 and four `F` round sockets at y = 24, at x and z of plus or minus 10, so 20 LDU apart and lined up, plus one square socket; 3701 has three Technic holes at x = -20, 0 and 20, y = 10, with the same orientation; 2780 has one `M` pin cylinder and one `F` axle hole, both centered on the origin along x. The run's wall time and peak memory are noted for plan 7. The commands, from the repository root, with `$D` an empty folder outside the repository:

```sh
cargo build --release --locked
gh release download sources-2026-12-15-1 --pattern complete.zip --pattern shadow-library.zip --dir "$D"
./target/release/brick-part-data sources unpack --archive "$D/complete.zip" --dest "$D/library"
./target/release/brick-part-data sources unpack --archive "$D/shadow-library.zip" --dest "$D/shadow"
/usr/bin/time -v ./target/release/brick-part-data connections --ldraw "$D/library/ldraw" \
  --shadow "$D/shadow/LDCadShadowLibrary-9b1131fb1991f8c0bfc072325e4e12f6271aba35" \
  --pins sources/pins.json --out "$D/out"
```

Expected: `unpacked <n> files` twice, then `6461 parts with connection points, 1360 without; 382 with points off the part, 284 updated after the Shadow Library`, nothing else on standard error but the timing, and `$D/out/connections/` holding one JSON file per part with points.
