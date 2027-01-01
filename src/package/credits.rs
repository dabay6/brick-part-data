//! The credits, the readme and the license texts of a release: each source with its version, link and
//! license, which license covers which file or folder, every author of every LDraw file used, and the
//! trademark statement (LIC-2, LIC-3, LIC-4, PKG-2); and what a reader needs to know of every point's
//! directions and place (RND-3a, RND-3b), of tube points (TRL-2, TRL-3) and of tires, wheels, glass and
//! frames (REL-2, REL-3).

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::connections::by_hand::JointKind;
use crate::connections::fits::Fits;
use crate::grids::fill::SUSPECT_PERCENT;
use crate::ldraw::file::Header;
use crate::ldraw::library::Library;
use crate::ldraw::resolve::{Credits, license_names};
use crate::package::colors::CONFIG_FILE;
use crate::package::find;
use crate::package::index::{FORMAT_VERSION, Index};
use crate::package::version::Version;
use crate::sources::pins::Pins;
use crate::tables::renames::Rename;

/// The credits, inside the output folder.
pub const CREDITS_FILE: &str = "CREDITS.md";
/// The readme, inside the output folder.
pub const README_FILE: &str = "README.md";
/// The folder of license texts, inside the output folder.
pub const LICENSES_FOLDER: &str = "licenses";
/// The license texts the LDraw library holds, each with the name it is given in the licenses folder.
const LDRAW_LICENSES: [(&str, &str); 2] = [("CAlicense4.txt", "CC-BY-4.0.txt"), ("CAlicense.txt", "CC-BY-2.0.txt")];
/// The license text the Shadow Library holds, with the name it is given in the licenses folder.
const SHADOW_LICENSE: (&str, &str) = ("LICENSE.md", "CC-BY-SA-4.0.md");
/// The license the color table's file is credited under: it states none, and LIC-2 puts the LDraw
/// files' data under CC BY 4.0 unless a file says CC BY 2.0.
const CONFIG_LICENSE: &str = "CC BY 4.0";

/// Copies the license texts from the LDraw library's folder, `ldraw`, and the Shadow Library's,
/// `shadow`, into the licenses folder in `out`.
///
/// # Errors
///
/// Fails when a text is missing or cannot be copied.
pub fn write_licenses(ldraw: &Path, shadow: &Path, out: &Path) -> Result<()> {
    let folder = out.join(LICENSES_FOLDER);
    fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;
    let texts = LDRAW_LICENSES.iter().map(|(from, to)| (ldraw, *from, *to)).chain([(
        shadow,
        SHADOW_LICENSE.0,
        SHADOW_LICENSE.1,
    )]);
    for (dir, from, to) in texts {
        let from = find(dir, from)?;
        fs::copy(&from, folder.join(to)).with_context(|| format!("copying {}", from.display()))?;
    }
    Ok(())
}

/// The authors of every LDraw file used, under each license their files carry: the files each part's
/// shape reaches, as the index gives them, each rename file still in the library, and the file that
/// defines the colors, in the LDraw library's folder `ldraw`.
///
/// # Errors
///
/// Fails when a rename file or the colors' file cannot be read.
pub fn authors(index: &Index, library: &Library, renames: &[Rename], ldraw: &Path) -> Result<Credits> {
    let mut authors = Credits::new();
    for credits in index.parts.iter().filter_map(|part| part.credits.as_ref()) {
        for (license, names) in credits {
            authors
                .entry(license.clone())
                .or_default()
                .extend(names.iter().cloned());
        }
    }
    for rename in renames {
        let key = format!("{}.dat", rename.name);
        if !library.contains(&key) {
            continue;
        }
        let header = Header::read(&library.text(&key)?);
        if !header.author.is_empty() {
            for license in license_names(&header.license) {
                authors.entry(license).or_default().insert(header.author.clone());
            }
        }
    }
    let path = find(ldraw, CONFIG_FILE)?;
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    let header = Header::read(&String::from_utf8_lossy(&bytes));
    if !header.author.is_empty() {
        authors
            .entry(CONFIG_LICENSE.to_owned())
            .or_default()
            .insert(header.author);
    }
    Ok(authors)
}

/// Writes the credits and the readme into `out`.
///
/// # Errors
///
/// Fails when a file cannot be written.
pub fn write(out: &Path, version: Version, pins: &Pins, authors: &Credits, fits: &Fits) -> Result<()> {
    let texts = [
        (CREDITS_FILE, credits(pins, authors)),
        (README_FILE, readme(version, fits)),
    ];
    for (name, text) in texts {
        let path = out.join(name);
        fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(())
}

/// The credits: each source with its version, link and license, which license covers which file or
/// folder, the trademark statement, and every author by license (LIC-3, LIC-4).
#[must_use]
pub fn credits(pins: &Pins, authors: &Credits) -> String {
    let mut text = String::from("# Credits\n\n");
    text.push_str(
        "This data was converted from the sources below by brick-part-data, \
         https://github.com/dabay6/brick-part-data.\n\n## Sources and licenses\n\n",
    );
    let _ = writeln!(
        text,
        "- The LDraw Parts Library, https://library.ldraw.org, up to update {}. Each file is under CC BY \
         4.0, CC BY 2.0, or both, as its header says (`licenses/CC-BY-4.0.txt`, \
         `licenses/CC-BY-2.0.txt`). These licenses cover `shapes/`, `grids/`, `colors.json`, \
         `renames.json`, `lookup.json`, `changes.json` and `index.json`, and the parts' names, their \
         descriptions and the replaced numbers in `search.json`. Each part's authors and licenses are in \
         `index.json` and in its shape's copyright field.",
        pins.ldraw.version
    );
    let _ = writeln!(
        text,
        "- The LDCad Shadow Library, https://github.com/RolandMelkert/LDCadShadowLibrary, commit {} of \
         {}, under CC BY-SA 4.0 (`licenses/CC-BY-SA-4.0.md`). This license covers `connections/`, the points \
         brick-part-data placed there by hand included, and `joints/`, which is worked out from them. The \
         tube points in `connections/` are worked out from the LDraw library's files, whose authors are named \
         below, and are offered under CC BY-SA 4.0 with the rest of the folder.",
        pins.shadow.commit, pins.shadow.date
    );
    let _ = writeln!(
        text,
        "- Rebrickable's downloadable data, https://rebrickable.com/downloads/, downloaded on {}: the \
         part and color numbers and their mappings in `catalog.json`, and the other numbers in \
         `search.json`. The data is sourced from Rebrickable, under its terms, \
         https://rebrickable.com/terms/.",
        pins.rebrickable.version
    );
    text.push_str(
        "\n## Trademarks\n\nLEGO is a trademark of the LEGO Group, which does not sponsor, authorize or \
         endorse this data.\n\n## Authors of the LDraw files\n\nThe authors of every LDraw file used, as \
         the files' headers name them, under each license their files carry.\n",
    );
    for (license, names) in authors {
        let _ = writeln!(text, "\n### {license}\n");
        for name in names {
            let _ = writeln!(text, "- {name}");
        }
    }
    text
}

/// The readme's part on searching for a part: what the search file holds, how a reader finds a part by a number
/// or by words, and which releases have no such file (FND-12).
const SEARCHING: &str = "\
## Searching for a part

A program in which a person searches for a part to place reads `search.json`. It needs `index.json` only for
a part's category and credits. `search.json` holds `format_version`, `version`, `source`, which says where the
numbers come from, and three maps:

- `parts`: the name of every part to offer, with its description. A part with no shape is not in it.
- `numbers`: each number that leads to parts of other names, with the list of those parts. It is one of
  Rebrickable's part numbers, or a number LDraw has replaced. When the two lead it to different parts, both
  are listed, Rebrickable's first.
- `without_print`: the name of a plain part, with the list of Rebrickable's numbers for its prints that this
  release draws as that plain part.

Every number is in lower case. To find one, write what the person typed in lower case. Take the parts whose
list in `without_print` holds it, then those `numbers` gives for it, then the part of that name in `parts`,
each part once. A number can bring up more than one: `4738a` is a chest with slots in LDraw, and one without
them at Rebrickable. Show a part that came from `without_print` as lacking its print.

To find words, look for them in the descriptions, ignoring case. How words are matched is up to the reader.

Release 2.0.6 and those before it have no `search.json`.";

/// The readme's part on every point's directions and place in its part's list: how a reader makes the directions
/// exact, when their length means something, and that a place is good for one release (RND-3a, RND-3b).
const POINTS: &str = "\
## Reading a connection point

The three columns of a point's `orientation` are its x, y and z directions. For every type but `tube`, whose
directions are described below, they can be slightly off one unit long or off square, since LDraw writes a turn
with rounded numbers, and a few are off square by several degrees. Make them exact before placing a part by
them: keep y, make x square to it, and take z square to both, on the side it already is.

A longer or shorter direction means something where the point's `scale` value allows it, as on an axle hole.
The length of y then multiplies the lengths in `secs`, and the length x and z share multiplies the radii
there; `secs` lists the sections of a `cyl` point, each a shape, a radius and a length. Take those lengths
before making the directions one unit long.

A point's place in its part's list is good for one release: do not carry it over from another. The first
release after 2.0.3 gave some parts points they had lacked, which moved others to later places in those parts'
lists.";

/// The rest of that part, on shafts, holes and clips: where a point's line runs, what the words in its `values` mean,
/// which ends are closed and how a stud's hollow is written, and which of it is only what the designer does (GSS-1 to
/// GSS-4, GSS-6).
const LINES: &str = "\
A point of type `cyl` is a shaft when its `gender` is `M`, such as a stud, a pin, an axle or a bar, and a hole
when it is `F`. A point of type `clp` is a clip, which holds a shaft: it has one `radius` and one `length` in
place of `secs`, and what is said above of the lengths in `secs` holds for that `length` too. Each of these
points has a line, and a shaft lies along the line of the hole or the clip it is in:

- It runs toward the point's -y, through the sections in the order of `secs`.
- It starts at `position`, or has its middle there when `center` is `true`. A `center` left out is `false`.

The words in `values` are those of the program LDCad, which the Shadow Library is made for. LDCad's page on them
is https://www.melkert.net/LDCad/tech/meta. What this readme says the designer does is not on that page: it is how
one brick designer that reads these releases joins parts, and a reader can choose otherwise. Where a line starts
is not on it either, and was read off the points. This readme does not say which shafts fit which holes and
clips: how wide, how deep or how far askew.

- `group`, on some points, limits what a point joins to points with the same `group`, as LDCad's page says. The
  designer joins a shaft to a hole or a clip only when both have the same one, or neither has any.
- `slide` is `true` on a point smooth enough for a part to slide along its line, and `false` when it is left out,
  as LDCad's page says. It is often on a hole and not on what goes in it, so the designer lets a joined pair
  slide when either of the two says `true`. The designer also takes a clip to slide unless it says `false`, which
  differs from LDCad's page, since a bar can be held anywhere along its length. A shaft that says `true` slides
  even in a clip that says `false`.
- `id` is a name by which the library's files drop a point they would otherwise take over, as LDCad's page says.
  Joining does not need it. The designer uses a few to choose what it offers while a part is being placed: a
  stud also fits a Technic pin or axle hole, `connhole`, `connhol3`, `axleHole` or `axleHole3`, and it does not
  offer those as places for a stud.
- `mirror` matters only to the converter that makes these files.
- `match`, on `gen` points, is `group` or `size`, and seems to say whether sizes are compared. LDCad's page does
  not have it, and it is missing from many points, some of which fit a partner of another size. The designer does
  not read it.

`caps` says which ends of a `cyl` point's line are closed, as LDCad's page has it. End A is where the line starts,
and end B is the far one:

- `none`: both are open.
- `one`: B is closed on a hole, and A on a shaft.
- `two`: both are closed.
- `A` or `B`: that one is closed.

Which end of a hole a shaft goes in at, and which way round, is not on LDCad's page, and was read off the points.
A stud's line runs from its foot to its tip. In most holes for a stud end A is the mouth: the stud's foot is
there, and the two lines run the same way. In a hole whose `caps` is `A` the mouth is end B: the stud's foot is
there, and the two lines run opposite ways. The bore inside many hats, hair pieces and helmets is written so, as
in hair piece `10048`. A hole open at both ends is entered from either, so a shaft's line may run either way in
it. The designer does not read a shaft's `caps`.

One bore can be listed as more than one hole, with different `caps`. Round brick `3062b` has the hole
`R 6 20   R 4 8`, open at both ends, and on the same line a hole `R 6 4`, stretched to 20 LDU, whose `caps` is `A`.
The designer takes two mouths at one place that face the same way as one, for one stud, and lets a shaft in when
any of the holes does.

A stud's hollow takes a bar, and is written in one of two ways. This is not on LDCad's page, and was read off the
points. The designer takes both as a hole like any other:

- As a hole of its own, `R 4 4`, that starts at the top of the stud and runs down into it, as on Technic brick
  `3700`.
- As the narrow last section of a hole open at both ends that comes up through the part: `R 4 8`, after `R 6 20`,
  on `3062b`. A bar enters it from the top, at the hole's end B.

So a reader needs no way to tell a stud's hollow from another hole of radius 4, such as the one for the pivot of
hinge base `2429`. An `id` does not tell it: `studO` is on most hollows, and also on the studs round them.";

/// The readme's part on hinges: which finger points make one, what its entry holds and how a reader applies its
/// stops (FIL-6).
const HINGES: &str = "\
## Hinges and where they stop

`joints/joints.json` holds `format_version`, `version`, `hinges` and `balls`. `hinges` lists every hinge joint
a point of one part makes with a point of another, or of another copy of the same part, under the first half's
part name, then the second's. Look each name up in `lookup.json` first, so a printed part has the hinges of
its plain part, and an old name those of the part it leads to.

Two connection points of type `fgr`, rows of hinge fingers, make a hinge joint when they have the same
`group`, or neither has one, the same `radius`, or neither has one, and either:

- the same `seq`, one with `genderofs` `M` and the other with `F`; or
- one is a single finger, a `seq` of one width with `genderofs` `M`, and the other's row has a gap
  whose width is within 0.5 LDU of it. Each such gap is a joint of its own.

A row's widths run toward the point's -y, by turns a finger and a gap, a finger first when `genderofs` is
`M`. The row is centered on the point, unless `center` is `false`: then it starts there. The first half is the
one whose row starts with a finger, or the single finger. A joint already made inside an assembly is not
listed, and of two points of a part that are alike and in one place, only the first is.

Each joint has:

- `points`: each half's point, by its place in `points` in its part's file in `connections/`, from 0.
- `gap`: for a single finger, which gap of the second half's row it goes in, from 0 in the order of `seq`.
- `same`: where the hinge is free to turn when the two points' y directions are the same way, and
  `opposite`: when they are opposite ways, where the halves can go together so too.
- `by_hand`: which of those two were set by hand, if any.

Put the two halves together with their points' y directions along one line and the middles of their rows
at one place, or a single finger's middle at the middle of its gap. The angle is the turn about the first
half's y direction, by the right-hand rule, from its x direction to the second half's. `same` and `opposite`
each list the free ranges of that angle in whole degrees, every one from its first angle, from -180 to 179, to
its last, so a range across 180 reads `[72, 288]`. A hinge that never stops has the one range `[0, 360]`.

In place of the ranges there can be a reason why they are not known: `no-solid` (a half's shape has a gap, so
it has no solid to trust), `blocked` (the halves, as drawn, meet at every angle), `catches` (the drawn teeth of
a locking hinge hold it at one click), `skipped` (a half is too big) or `by-hand` (what was worked out is not to be
trusted). A joint with a reason, one that is not listed and a reason a reader does not know all mean
the same: no known stop, so it turns freely.

A joint that a design places outside every free range is not to be moved or refused, only left without a
stop. The stops cover the joint's own two halves and nothing else nearby. They come from drawn shapes, not
from real parts, so they can be a few degrees off. A release has no friction and no click steps.";

/// The readme's part on balls: which ball points make a joint, what its entry holds and how a reader applies its
/// tilts (FIL-6).
const BALLS: &str = "\
## Balls and how far they tilt

`balls` in `joints/joints.json` lists every ball joint in the same way, under the ball's part name, then the
socket's. A connection point of type `gen` whose `bounding` is `sph` and a radius is a ball when its `gender`
is `M`, and a socket when it is `F`. A ball and a socket make a ball joint when they have the same `group`, or
neither has one, the same `bounding`, and both a `placement` of `free`. A reader still pairs points of every
other type itself, balls that are not `free` included. The part on other made-to-fit points, below, says how for
those balls and for the other points of type `gen` that are not fit points.

Such a point has two directions, each of length 1, in the part's coordinates, in its part's file in
`connections/`. `out` is the way the ball's stem leaves it, or the socket opens. `up` is the part's own up,
which is -y, made square to `out`; when `out` is within 5 degrees of up or down, it is the part's z made
square to it. They were worked out from the part's shape, unless `out_by_hand` is `true`. A point has neither
when its shape gives no single way, such as a ball in the middle of an axle. The first release with them lists
every part that has such a point as having changed connection points, but no point moved.

Each joint has:

- `points`: the ball's point, then the socket's, by its place in `points` in its part's file, from 0.
- `tilts`: how far the ball can tilt, in whole degrees, in 16 directions.
- `by_hand`: `true` when the tilts were set by hand.

Put the two points at one place, their `out` the same way and their `up` the same way: there the ball is not
tilted. Direction 0 tilts the ball's `out` toward the socket's `up`, and the others follow every 22.5 degrees,
by the right-hand rule about the socket's `out`. Between two directions, take the tilt by straight
interpolation, so that the 16 make one closed curve round the socket's `out`. A tilt of 180 means that the
ball never meets its socket that way, and 180 in all 16 that it turns freely. Turning the ball about its own
stem has no stop, and does not change its tilts.

In place of the tilts there can be a reason why they are not known, as for a hinge: `no-direction` (a point
has no `out`), `no-solid`, `blocked` (the ball, as drawn, can hardly tilt any way), `catches` (it catches on
its drawn socket), `skipped` or `by-hand`. What is said above of a hinge with a reason, or outside its free
ranges, and of what the stops cover and come from, holds for a ball too.";

/// The readme's part on tubes: what a tube point is, how a reader takes one, and what it does not promise
/// (TRL-2).
const TUBES: &str = "\
## Tubes

Under a plate or a brick two studs wide or more stand round tubes, which hold the studs of the part below
between them. A stud also fits inside a tube, half a stud off the studs' own grid. A connection point of type
`tube` marks one:

- `position` is the tube's mouth, the middle of its open end.
- A stud enters along minus Y of the `orientation`: the matrix's second column, turned round, points
  from the mouth into the tube. A reader makes that direction one unit long.
- The length of that column, times 4 LDU, is the length of the tube as its tube file draws it: 4 for a
  plate's and 20 for a brick's, and less than a stud's 4 for a few. A tube under a sloped ceiling is longer
  than that on its high side.
- `values` is empty.

`tube` is this project's own type. The LDCad Shadow Library leaves tubes out on purpose: a reader that took
them all the time would snap parts half a stud off. So a reader should take a tube point only when the
person asks for it. A stud seated in a tube is a join like any other.

A tube point does not promise that the tube is empty or that a real stud fits: another piece of an assembly
may sit in it, and the part's solid grid shows that.

The tubes of a part are its tube points. Some of them stand where the part also has an ordinary socket at the
same mouth, facing the same way: a point of type `cyl` whose `gender` is `F` and whose first section is round
and 6 LDU in radius. A reader should take such a pair as one place:

- When the part has another ordinary socket beside it, the place is a tube's, and a reader takes it only when
  the person asks for tubes. A socket is beside it when its mouth is less than 20 LDU away, it faces the
  same way, and it has no tube point at its own mouth. Those round a tube are 10 LDU off in both level
  directions, so about 14 LDU away.
- With none beside it, the place is the socket's, and a reader takes it without being asked.

An ordinary socket's mouth is its `position`, and a stud enters it along minus Y of its `orientation`, as with
a tube. But when its `caps` is `A`, both are turned round: its mouth is the far end of its line, and a
stud enters along plus Y. So on part `54383` the socket that starts at `[10, 4, -20]` and the tube point at
`[10, 8, -20]` have one mouth and face the same way.

brick-part-data works the tube points out from the LDraw files: a part has one at each tube it draws with one
of LDraw's tube files, `stud4.dat` and the like. A tube a part draws without one of those files has a point
when it was placed by hand, marked `added`, and may be missing otherwise.

In a part's file the tube points follow the Shadow Library's points and those placed by hand, so adding them
moved no point, and `points` in `joints/joints.json` name the points they did. The first release with tube
points lists every part that has one as having changed connection points.";

/// The readme's part on tires, wheels, glass and frames, before its list of library groups (REL-2).
const FITS: &str = "\
## Tires on wheels and glass in frames

A connection point of type `gen` is a fit point, by which a tire joins its wheel or window glass its frame,
when both of these hold:

- its `bounding` starts with `cyl`, for a tire or a wheel, or with `box`, for glass or a frame; and
- it has `added`, or its `group` is one of these groups of the LDCad Shadow Library's:";

/// The rest of that part (REL-2).
const FITS_JOIN: &str = "\
Two fit points join when their `group` is the same and their `gender` opposite: `F` for a tire or a frame, `M`
for a wheel or glass. The sizes in `bounding` are not compared, since a tire's and its wheel's differ. A
group's name can change in a later release, so a reader compares the names and keeps none of its own.

- For `cyl`, put the two positions at one place and the two y directions along one line, the axle. Any turn
  about it is right, and so is either way round.
- For `box`, put the two positions at one place and all three directions the same way.

A point takes one partner at a time. One with `filled` set to `true` takes none: it is in an assembly that
holds its partner already, such as a wheel with its tire on. `filled` is new in the first release with fit
points placed by hand, so that release lists every such assembly as having changed connection points.
`filled` itself moved no point.

Points of tires or of wheels in one part, of one `gender`, that lie on one axle line, within 1 LDU, and within
15 LDU of each other along it, take one partner between them. Wheel `6014a` has two such points. The one whose
`group` is `rim8_6` is a mistake of the Shadow Library's: the tires of that group are too small for it.
The `rim8_6` point of wheel `2927` is a mistake of its too: no tire goes on that wheel.

A frame such as `60593` also has a hinge point, for glass that opens. The two share one opening, so once
either is used the other is not free. The points do not say so; the parts' solid grids show it.

A set model made by someone else may have a tire a few LDU from its place. A reader that looks for joined
parts in one should allow for that along the axle.";

/// The readme's part on the other `gen` points: which two join and how they are placed, and which of it is only what
/// the designer does or this project's advice (GSS-5).
const OTHER_FITS: &str = "\
## Other made-to-fit points

This part is about the points of type `gen` that are neither balls with a `placement` of `free` nor fit points.
They mark shapes that go only with a few others, such as a drawer or a battery box. LDCad's page says only that
such points match by `group` alone, and that `bounding` helps to choose between pairs that are close together. The
rest of this is what the designer does (see above), but for two pieces of advice, which are this project's own.

- Two such points join when one's `gender` is `M` and the other's `F`, and they have the same `group`, or neither
  has one. One with a `group` and one without never join. A few groups have points of one `gender` only, and
  those join nothing.
- A ball, whose `bounding` is `sph` and a radius, joins only a socket, which is `sph` too, and only one with the
  same `bounding`. Put their positions at one place: they may point any way. This holds too when just one of the
  two is `free`.
- Points of other shapes that have a `group` join whatever their `bounding`, since parts that fit can differ in
  it: window `60592` and its lattice pane `38320` do, by half an LDU. Without a `group`, they join only when their
  `bounding` is the same.
- Put the positions of points of other shapes at one place and their y directions the same way. Their x directions
  are the same way too, or opposite. When either `bounding` starts with `cyl`, any turn about y is right.
- A point takes one partner at a time. `filled` is set only on fit points, so an assembly can list other points
  that are taken and do not say so. This project's advice: look for a partner in the same part that is in place
  already, and take both as used.
- The same `group` can let two parts through that do not fit. Drawer `4536` has the `group` of the bigger cabinet
  `2`, but goes in cupboards such as `4532`. This project's advice: with a choice of partners, take one with the
  same `bounding` first. A reader keeps no `group` names of its own, as with fit points.";

/// The readme's part on fit points, with the library groups and the tires and glass left without a point that
/// `fits` holds (REL-2, REL-3).
fn fit_points(fits: &Fits) -> String {
    let mut text = format!("{FITS}\n\n");
    for group in &fits.library_groups {
        let _ = writeln!(text, "  - `{group}`");
    }
    let _ = write!(text, "\n{FITS_JOIN}");
    for (kind, what) in [(JointKind::Tire, "tires"), (JointKind::Glass, "glass parts")] {
        let without: Vec<String> = fits
            .without
            .iter()
            .filter(|part| part.kind == kind)
            .map(|part| format!("`{}`", part.part))
            .collect();
        if !without.is_empty() {
            let _ = write!(
                text,
                "\n\nThese {what} were looked at and have no fit point, since nothing was found that they go on or \
                 in: {}.",
                without.join(", ")
            );
        }
    }
    text
}

/// The readme: what is where in the release, which license covers each file and folder, how a reader treats
/// the format version and what it does not know, how a reader opening a design goes through the lookup, how one
/// searches for a part, how exact a point's directions are, how a shaft, a hole and a clip are read, what the
/// entries of a hinge and a ball hold, what a tube point is, how tires, wheels, glass and frames join by the
/// points `fits` tells of, how the other made-to-fit points join, and what a suspect grid is, with the
/// threshold this release used (PKG-2, OUT-8, OUT-9,
/// OUT-10, NAM-4, NAM-5, LKP-5, LKP-6, FMT-2, FIL-6, TRL-2, RND-3a, GSS-1, GSS-5, FND-12, FND-13).
#[must_use]
pub fn readme(version: Version, fits: &Fits) -> String {
    let fit_points = fit_points(fits);
    format!(
        "# Part data {version}

Brick part shapes, connection points and solid grids, converted from openly licensed part libraries
by brick-part-data, https://github.com/dabay6/brick-part-data. Lengths are in LDraw units (LDU): 1
LDU is 0.4 mm. Every part's files are named by its LDraw file name without `.dat`, in lower case.

This is format version {FORMAT_VERSION}. A reader ignores fields it does not know, in the index and
in every other JSON file of the release, and connection points of types it does not know, and
refuses only a `format_version` it does not know.

## Opening a design

A reader opening a design file goes through `lookup.json`, and needs neither `index.json` nor
`renames.json`, which are for builds, change lists, a part's category and credits. A part the design file
carries itself is drawn from the design file; only a part reference it does not carry is looked up.
To turn a part reference into a name, write it in lower case, read `\\` as `/`, and remove a trailing
`.dat`. A reference that still holds a `/`, such as `s/3001s01`, is not a part a design can use, and
is not in the lookup.

`lookup.json` holds `format_version`, `version` and `names`, which maps every name a design can use
to one entry:

- A string, for a part drawn as itself: `s`, as it has a shape, then `c` if it has connection
  points, `g` if it has a solid grid, and `-` if a parts picker should not offer it, as for an
  obsolete part. Its files are `shapes/<name>.glb`, and `connections/<name>.json` and
  `grids/<name>.grid` when its entry says it has them.
- `[\"r\", part]`, for an old name drawn as another part, and `[\"p\", part]`, for a printed part
  drawn as its plain part: a stand-in, which a reader shows as one. Either may add where the part
  sits in the name's coordinates, as twelve numbers: its position x, y and z in LDU, then its
  rotation matrix row by row; then the color number the part is fixed in. With a color, the twelve
  numbers are always there. `part` always names a part drawn as itself, so a reader looks up at most
  one more entry.
- `[\"n\", reason]`, for a name with no shape: `sticker`, `flexible-section` (a piece of a bendable
  part), `not-converted` (a helper fragment or another file left out on purpose) or `failed` (its
  build failed).

A reader shows as having no shape a name the lookup does not hold, which this release does not know
(a part the design file should carry, or a typing error), an entry whose first element is a letter
it does not know, and a reason it does not know. It ignores a letter it does not know in a string
entry, and elements after the ones it knows in a list entry. It takes a part's file paths only from
the entry of a name the lookup holds, never by building a path from a name in a design file. The
`file` of a part number in `catalog.json` is looked up the same way. With `shown_plain`, that name is
the plain part of a printed part, which a reader shows as a stand-in. A release's files never change:
cache them by the release's `version`.

{SEARCHING}

## What is where

- `lookup.json`: every name a design can use, and what it draws (see above).
- `search.json`: every part to offer in a search with its description, and the numbers that lead to it (see
  above).
- `index.json`: the format version, what the build came from, and every part with its description,
  its authors and licenses, each of its files with their checksums, whether its grid is suspect, and
  why it lacks any.
- `shapes/<part>.glb`: each part's shape, a GLB that uses `EXT_meshopt_compression` and
  `KHR_mesh_quantization`.
- `connections/<part>.json`: each part's connection points, in the part's coordinates. A point with
  `added` set to `true` was placed by hand by brick-part-data, whatever its type; a point of type `tube`
  without it was worked out by brick-part-data from the LDraw files (see below); every other point is the
  LDCad Shadow Library's. `filled` marks a point that takes no partner (see below). `out` and `up` say which
  way a ball or a socket points (see below).
- `grids/<part>.grid`: each part's solid grid of 1 LDU cubes: the center of its first cube as three
  little-endian 32-bit integers, its size in cubes as three little-endian 32-bit unsigned integers,
  then one bit a cube, from the lowest bit of each byte, x fastest, then y, then z.
- `joints/joints.json`: every hinge two parts can make, with the angles at which it stops, and every ball
  joint, with how far the ball tilts (see below).
- `colors.json`: every LDraw color by number, with its color, edge color, alpha and finish.
- `catalog.json`: Rebrickable's part and color numbers, each with the LDraw name or color it is, if it
  has one; `lookup.json` says what the name draws.
- `renames.json`: old LDraw names, each with the part it leads to and how that part is placed. Two,
  `32531` and `32532`, are not placed as LDraw's own files say when those turn the brick a quarter turn:
  the brick each name stood for was not turned.
- `changes.json`: what changed since the release before. Of `catalog.json` it says only how many part
  numbers draw another part; the release's `run-report.json`, beside the archive, lists them. `joints` counts
  the hinges and the balls added, removed and changed, and is `null` when the release before had no
  `joints/joints.json`.
- `CREDITS.md`: the sources, their licenses, and every author.
- `licenses/`: the license texts.

{POINTS}

{LINES}

{HINGES}

{BALLS}

{TUBES}

{fit_points}

{OTHER_FITS}

## Suspect grids

Where `index.json` lists a part's grid, `suspect` is `true` when the grid's solid cubes fill less
than {SUSPECT_PERCENT}% of the grid's own box, the box that fits tightly around them, and `false`
otherwise. `true` is often right for a thin or open part, but it can also mean that a gap in the
part's surface let the fill in or took the part away. `false` means only that this test did not
trip, not that the grid is right: a hollow grid with thick enough walls passes it.

## Licenses

- `shapes/`, `grids/`, `colors.json`, `renames.json`, `lookup.json`, `changes.json` and
  `index.json`: CC BY 4.0, or CC BY 2.0, or both, as the LDraw files they come from are;
  `index.json` gives each part's.
- `connections/`: CC BY-SA 4.0, as the LDCad Shadow Library is, the points placed by hand included.
  The tube points are worked out from the LDraw library's files, and are offered under that license with
  the rest of the folder.
- `joints/`: CC BY-SA 4.0 too, since it is worked out from those points.
- `catalog.json`: data sourced from Rebrickable, under its terms.
- `search.json`: the parts' names, their descriptions and the replaced numbers come from LDraw files, and are
  under those files' licenses, as `index.json` is; the other numbers are sourced from Rebrickable, under its
  terms.
"
    )
}
