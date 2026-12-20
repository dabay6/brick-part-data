//! Which way a ball's stem leaves it or a socket opens, worked out from the part's shape round the ball
//! point, and the part's up made square to that (JNT-3). A ball point's own orientation gives neither.

use std::collections::{BTreeMap, BTreeSet};

use crate::connections::convert::{Written, round_direction};
use crate::grids::fill::{Filled, Flooded, flooded};
use crate::joints::ball::{BALL, BallPoint};
use crate::joints::by_hand::Out;
use crate::joints::half::{cube, each, to_f64};
use crate::joints::row::{along, dot, unit};
use crate::ldraw::file::Point;
use crate::ldraw::resolve::Triangle;

/// How many cubes there are to the LDU of the solid the shape round a ball is looked at on.
const PER_LDU: u32 = 4;
/// The most cubes a part's bounding box may hold to be looked at.
const CUBE_LIMIT: u64 = 500_000_000;
/// How far beyond the ball's radius the shape is looked at, in LDU: a ball as drawn ends inside that, and
/// the walls of a socket reach past it.
const BEYOND: f64 = 1.0;
/// How far from that radius a cube's center may be, in cubes, to count as at it: half a cube's diagonal,
/// so the cubes leave no hole between them.
const SHELL: f64 = 0.87;
/// The most the second largest patch may hold of what the largest does, when the patches are where a ball's
/// part is solid: more is a second stem.
const STEM_SHARE: f64 = 0.1;
/// The same when they are where a socket is open. A socket can have a smaller hole at its back.
const OPENING_SHARE: f64 = 0.5;
/// The shortest the mean of a patch's directions may be, each of length 1, and still point one way.
const ONE_WAY: f64 = 0.03;
/// How near one of the part's axes a direction is set to it, in degrees.
const AXIS_WITHIN: f64 = 3.0;
/// How near up or down, in degrees, a direction leaves no up of its own (JNT-3).
const UPRIGHT_WITHIN: f64 = 5.0;
/// LDraw's up.
const UP: Point = [0.0, -1.0, 0.0];

/// Gives each ball or socket among `points`, those of `part`, which `triangles` draws, its `out` and `up`: as
/// `set` corrects it, or as the part's shape has it (JNT-3, FIX-1).
pub(crate) fn point_out(points: &mut [Written], part: &str, triangles: &[Triangle], set: &[Out]) {
    let balls: Vec<BallPoint> = points
        .iter()
        .enumerate()
        .filter_map(|(at, point)| BallPoint::read(at, point))
        .collect();
    if balls.is_empty() {
        return;
    }
    for (ball, drawn) in balls.iter().zip(outs(triangles, &balls)) {
        let by_hand = set.iter().find(|set| set.point.names(part, BALL, &ball.position));
        let by_hand = by_hand.and_then(|set| unit(set.out));
        let point = &mut points[ball.point];
        if let Some(out) = by_hand.or(drawn) {
            point.out = Some(out.map(round_direction));
            point.up = Some(up(&out).map(round_direction));
            point.out_by_hand = by_hand.is_some();
        }
    }
}

/// The way each of `balls` points out of the part `triangles` draws, in their order; none where the shape
/// gives no single way, or cannot be filled in.
fn outs(triangles: &[Triangle], balls: &[BallPoint]) -> Vec<Option<Point>> {
    match flooded(triangles, PER_LDU, CUBE_LIMIT) {
        Ok(Flooded::Filled(filled)) => balls.iter().map(|ball| out(&filled, ball)).collect(),
        _ => vec![None; balls.len()],
    }
}

/// The way the stem of `ball` leaves it, or the socket opens: the middle of the one patch of the sphere just
/// beyond the ball where `filled`, its part, is solid, or where it is open.
fn out(filled: &Filled, ball: &BallPoint) -> Option<Point> {
    let center = ball.position.map(|value| value * f64::from(PER_LDU));
    let reach = (ball.radius + BEYOND) * f64::from(PER_LDU);
    let mut left = BTreeMap::new();
    let low = center.map(|value| cube(value - reach) - 1);
    let high = center.map(|value| cube(value + reach) + 1);
    each(low, high, |at| {
        let way = along(&at.map(to_f64), &center, -1.0);
        let far = dot(&way, &way).sqrt();
        if (far - reach).abs() <= SHELL && filled.solid(at) == ball.is_ball {
            left.insert(at, way.map(|value| value / far));
        }
    });
    let mut patches = patches(left);
    patches.sort_by_key(|patch| std::cmp::Reverse(patch.len()));
    let count = |at: usize| {
        patches.get(at).map_or(0.0, |patch: &Vec<Point>| {
            to_f64(i64::try_from(patch.len()).expect("a patch has few cubes"))
        })
    };
    let share = if ball.is_ball { STEM_SHARE } else { OPENING_SHARE };
    if count(0) == 0.0 || count(1) > share * count(0) {
        return None;
    }
    let sum = patches[0].iter().fold([0.0; 3], |sum, way| along(&sum, way, 1.0));
    let mean = sum.map(|value| value / count(0));
    if dot(&mean, &mean).sqrt() < ONE_WAY {
        return None;
    }
    let way = unit(mean)?;
    let on_axis = |value: f64| value.abs() >= AXIS_WITHIN.to_radians().cos();
    Some(if way.iter().any(|value| on_axis(*value)) {
        way.map(|value| if on_axis(value) { value.signum() } else { 0.0 })
    } else {
        way
    })
}

/// The cubes `left` holds, as patches whose cubes touch, by face, edge or corner.
fn patches(mut left: BTreeMap<[i64; 3], Point>) -> Vec<Vec<Point>> {
    let mut patches = Vec::new();
    while let Some((start, way)) = left.pop_first() {
        let mut patch = vec![way];
        let mut open = BTreeSet::from([start]);
        while let Some(at) = open.pop_first() {
            each(at.map(|value| value - 1), at.map(|value| value + 1), |beside| {
                if let Some(way) = left.remove(&beside) {
                    patch.push(way);
                    open.insert(beside);
                }
            });
        }
        patches.push(patch);
    }
    patches
}

/// The part's up made square to `out`, or its z when `out` is nearly up or down (JNT-3).
fn up(out: &Point) -> Point {
    let upright = dot(out, &UP).abs() >= UPRIGHT_WITHIN.to_radians().cos();
    let up = if upright { [0.0, 0.0, 1.0] } else { UP };
    unit(along(&up, out, -dot(&up, out))).expect("up is never along out: z is taken when it is")
}
