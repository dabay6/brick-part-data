//! Which finger points of two parts make a hinge joint, and which ball points a ball joint (JNT-1, JNT-2,
//! JNT-4, JNT-5).

use std::collections::{BTreeMap, BTreeSet};

use crate::joints::ball::BallPoint;
use crate::joints::row::{Row, SAME_PLACE, distance};

/// A hinge joint two parts can make: the rows that pair, by part and by the row's place in that part's
/// list, the first half's first (STP-3).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pair {
    /// The half whose row starts with a finger, or is the single finger of JNT-1 item 2.
    pub first: (String, usize),
    /// The other half.
    pub second: (String, usize),
    /// The gap of the second half's row the single finger goes in, from 0 in the order of its widths;
    /// none when the two whole rows pair.
    pub gap: Option<usize>,
}

/// The rows of one part that can still join another, and the gaps of theirs that are filled.
struct Open<'a> {
    part: &'a str,
    rows: Vec<(usize, &'a Row)>,
    filled: BTreeSet<(usize, usize)>,
}

impl<'a> Open<'a> {
    /// Leaves out the rows that repeat one before them (JNT-5), and those already joined inside the part
    /// (JNT-4).
    fn new(part: &'a str, all: &'a [Row]) -> Self {
        let mut rows: Vec<(usize, &Row)> = Vec::new();
        for (at, row) in all.iter().enumerate() {
            if !rows.iter().any(|(_, kept)| kept.repeats(row)) {
                rows.push((at, row));
            }
        }
        let mut joined = BTreeSet::new();
        let mut filled = BTreeSet::new();
        for (a, first) in &rows {
            for (b, second) in &rows {
                if !first.in_line(second) {
                    continue;
                }
                let meets = |offset: f64| distance(&first.middle, &second.place(offset)) <= SAME_PLACE;
                if whole(first, second) {
                    if meets(0.0) {
                        joined.extend([*a, *b]);
                    }
                    continue;
                }
                let gaps = second.gaps();
                for gap in single(first, second) {
                    if meets(gaps[gap].0) {
                        joined.insert(*a);
                        filled.insert((*b, gap));
                        if gaps.len() == 1 {
                            joined.insert(*b);
                        }
                    }
                }
            }
        }
        rows.retain(|(at, _)| !joined.contains(at));
        Self { part, rows, filled }
    }
}

/// Whether the two rows pair whole, `first` starting with a finger (JNT-1 item 1).
fn whole(first: &Row, second: &Row) -> bool {
    first.finger_first() && !second.finger_first() && first.mates(second) && first.as_wide(second)
}

/// The gaps of `second` that `first`, if it is a single finger, goes in (JNT-1 item 2).
fn single(first: &Row, second: &Row) -> Vec<usize> {
    if first.single_finger() && first.mates(second) {
        second.gaps_for(first)
    } else {
        Vec::new()
    }
}

/// Every hinge joint two of `parts` can make, sorted; each part is given with its rows. A part can join
/// another of its own kind.
#[must_use]
pub fn pairs(parts: &BTreeMap<String, Vec<Row>>) -> Vec<Pair> {
    let open: Vec<Open> = parts.iter().map(|(part, rows)| Open::new(part, rows)).collect();
    let mut found = Vec::new();
    for a in &open {
        for (first_at, first) in a.rows.iter().filter(|(_, row)| row.finger_first()) {
            for b in &open {
                for (second_at, second) in &b.rows {
                    let gaps: Vec<Option<usize>> = if whole(first, second) {
                        vec![None]
                    } else {
                        single(first, second)
                            .into_iter()
                            .filter(|gap| !b.filled.contains(&(*second_at, *gap)))
                            .map(Some)
                            .collect()
                    };
                    found.extend(gaps.into_iter().map(|gap| Pair {
                        first: (a.part.to_owned(), *first_at),
                        second: (b.part.to_owned(), *second_at),
                        gap,
                    }));
                }
            }
        }
    }
    found.sort();
    found
}

/// A ball joint two parts can make: the points that pair, by part and by the point's place in that part's
/// list.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BallPair {
    /// The half with the ball.
    pub ball: (String, usize),
    /// The half with the socket.
    pub socket: (String, usize),
}

/// Every ball joint two of `parts` can make, sorted (JNT-2); each part is given with its ball points. A part
/// can join another of its own kind.
#[must_use]
pub fn ball_pairs(parts: &BTreeMap<String, Vec<BallPoint>>) -> Vec<BallPair> {
    let mut open: Vec<(&String, usize, &BallPoint)> = Vec::new();
    for (part, points) in parts {
        for (at, point) in points.iter().enumerate() {
            // One that repeats a point before it counts as that point (JNT-5), and one whose other half is
            // there already is joined (JNT-4).
            let same = |other: &BallPoint| point.mates(other) && point.meets(other);
            let repeats = points[..at]
                .iter()
                .any(|other| other.is_ball == point.is_ball && same(other));
            let joined = points.iter().any(|other| other.is_ball != point.is_ball && same(other));
            if !repeats && !joined {
                open.push((part, at, point));
            }
        }
    }
    let mut found = Vec::new();
    for (ball_part, ball_at, ball) in open.iter().filter(|(_, _, point)| point.is_ball) {
        for (socket_part, socket_at, socket) in open.iter().filter(|(_, _, point)| !point.is_ball) {
            if ball.mates(socket) {
                found.push(BallPair {
                    ball: ((*ball_part).clone(), *ball_at),
                    socket: ((*socket_part).clone(), *socket_at),
                });
            }
        }
    }
    found.sort();
    found
}
