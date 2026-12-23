# Keep the connection points of pieces LDraw turns with rounded numbers

**Status:** draft.

**Work item:** `2026-12-23-points-lost-to-rounded-turns`. No issue.

**Amends:** `docs/specs/2026-12-21-tube-points-under-parts-design.md`, GTH-3: its sentence that the length test for
every type but tubes "stays as it is", at one part in a million. The rest of GTH-3 stands.

**Whose decisions these are:** the owner is the person who owns this repository and approves this spec. A choice
marked **session's call** was made by the assistant session that wrote it, and the owner can change it.

## Intent

This repository converts the LDraw brick library into part data. A part's **connection points** say where other
parts attach to it. They come from the Shadow Library, a companion to LDraw, and a part **inherits** the points of
every file it is built from. An LDraw file places each such piece with a **reference**: a position and a 3 x 3
matrix that turns the piece and can also stretch it.

A stretched stud hole no longer fits a stud, so a point is dropped when its reference stretches it, unless the
point's own `scale` value allows that. `through` in `src/connections/inherit.rs` decides this by comparing the
length of each of the point's axes before and after the reference. It calls an axis stretched when the length
changes by more than one part in a million (`SAME_LENGTH`).

LDraw writes a turn by an angle with rounded numbers, such as 0.985 and 0.17 for ten degrees. That alone changes a
length by up to 0.5%, so pieces that are only turned lose their points. Torso `12896` is an assembly: a torso, two
arms, a hand and a baseball glove. It should have 15 points (5, 3, 3, 3 and 1), and has only the torso's 5.

**Measured** on the sources of release 2.0.3 with a throwaway copy of the converter:

| Largest change in an axis's length, where a point is dropped today | Drops |
|---|---|
| over 0.0001%, up to 0.9% | 1,312 |
| between 0.9% and 10% | none |
| 10% and more | 276 |

A drop is counted once for each file it happens in, so one drop can cost several parts a point. The matrices of the
first group with a change over 0.1% were read one by one. All are rounded turns but for two cases, which LDraw
really stretched or squeezed, too little to matter: one reference makes a piece 0.5% longer, and the looped
bracelets `66821-f2` and `67196-f2` have their 42 studs squeezed by 0.9% in one direction. They have no points
today.

## Goals, non-goals and anti-goals

**Goals:**

- A piece that LDraw only turned keeps its points.
- So does one it stretched by so little that the same parts still fit, as the bracelets' studs.

**Non-goals:**

- Leaving out points an assembly already uses itself, such as an arm's in its shoulder. An assembly lists the points
  of all its pieces (OUT-4 of `docs/specs/2026-12-14-part-data-converter-design.md`), and still does.
- Changing what happens to tube points, which have a rule of their own (GTH-3).
- A release. The owner releases this together with the second tire and glass plan of
  `2026-12-18-parts-with-no-connection-file`.

**Anti-goals,** failures even if it technically works:

- A part losing a point it has today, or one of today's points changing its values.
- A point kept on a piece stretched enough to matter (10% and more in today's library), where its `scale` does not
  allow it.

## Requirements

- **RND-1** For every point but a tube point, an axis counts as scaled by a reference only when its length changes
  by more than 1 in 100, relative to its length before or to 1, whichever is larger. The test that x and z are
  scaled alike uses the same 1 in 100. Everything else about which points pass stays as it is. The number is the
  session's call: it lies in the empty gap measured above, and the tube rule uses the same number for a tube's
  width. It applies at each reference, so small changes can add up through nested files; the largest total among the
  restored points is 0.9%.
- **RND-2** A point that passes keeps the axes the reference gives it, rounded numbers included. They are not made
  exact. Session's call: points are written that way today. 70 points with no `scale` value already have an axis
  more than 0.01% off one unit long, and the joint search makes directions square and one unit long itself.
- **RND-3** On the sources of release 2.0.3, the `connections` command gives 257 parts 1,784 more points: 1,677
  `cyl`, 50 `clp`, 47 `gen` and 10 `fgr`. 15 of those parts have none today. In every part, today's points keep
  their values and their order among themselves. Restored points stand where gathering puts them, so a point after
  one gets a later place in the list. Session's call: any gain of points does this, and `joints.json`, which names
  points by place, is made from the same build. `12896` has 15 points and `973`, the bare torso, still has 5.
- **RND-3a** The release readme (`src/package/credits.rs`) says, for the types other than `tube`, that a point's
  directions can be slightly off one unit long or off square, a few of them by several degrees, and how a reader
  makes them exact before placing a part: keep y, make x square to it, and take z square to both, on the side it
  already is. The joint search does it that way (`Row::read` in `src/joints/row.rs`). A longer or shorter direction
  still means something where a point's `scale` value allows it, as on an axle hole, and the readme keeps that
  apart. The readme's "Some 575" tubes that share a mouth with a socket becomes "Some 650": counted as GTH-5 counts
  them, they are 633 today and 657 with the restored points.
- **RND-4** Tests on small made-up libraries, as in `tests/inherit.rs`, show that a point with no `scale` value
  passes a turn written with rounded numbers and a squeeze of 0.9%, and is dropped by a reference that stretches it
  by 10%. The existing scale tests pass unchanged.
- **RND-5** `references/points/15038.json` is remade with `references remake` on this branch, since `15038` goes
  from 4 points to 8 and the references check would otherwise fail. It is committed after the owner has looked at
  the part on the review page. No other reference changes.
- **RND-6** Before the work is validated, a full build runs on those sources and passes its checks, and its
  `joints.json` is compared with one built without the change, matching points by position and not by place. Every
  joint that differs involves one of the 257 parts. The fit check (`src/checks/fits.rs`), which places the points of
  tires, wheels, glass and frames with the same `through`, gives the same results as before, as it did in the
  throwaway copy. The owner looks at `12896` and `15038` on the review page.

## Alternatives considered

- **A limit of 0.2%,** the value of the first trial. Rejected: it still drops 132 of the 1,784 points, among them
  the bracelets' 42 studs and points on pieces that are only turned.
- **Making each matrix an exact turn before using it.** Rejected: it has to tell a turn from a stretch first, which
  is the same limit again, and it would change points that are right today.
- **Correcting the parts by hand in `by-hand/`.** Rejected: 257 entries for one wrong number.

## Risks

- **A real stretch under 1 in 100 now passes.** The known ones are above, 0.5% and 0.9%. On a stud hole 12 LDU wide,
  1 in 100 is 0.12 LDU (0.05 mm), which no reader would notice.
- **A later LDraw update adds a stretch between 1% and 10%.** It is dropped, as today.
- **Turns that are also out of square.** The length test does not see this, today or after. In `30187c03`, six
  restored points, on the rider's hands, have two axes about 6 degrees from square, because LDraw's own matrix is.
  They are kept: `30228` already has such a point.
- **Restored points away from the part's surface.** The `connections` command lists such points as `off_part`. Three
  restored ones join that list, in `15396c01`, `30171c01` and `49737`. The last two already have one there from the
  same kind of piece. The list is a report and fails nothing.
- **New joints.** The `fgr` and some `gen` points can make hinges and ball joints that were never worked out. RND-6
  looks at them.

## Left to the builder

- Whether the limit shares a constant with `src/connections/tubes.rs`, and its name.
- Which numbers the tests use.
- Correcting comments that the change makes untrue.
