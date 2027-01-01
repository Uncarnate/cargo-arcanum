//! Shared call geometry and the polar curve between two function sigils.
use std::fmt::Write;

use crate::svg::{Point, polar};

pub(super) fn turn(from: f64, to: f64) -> f64 {
    (to - from + 180.).rem_euclid(360.) - 180.
}

/// Join two polar coordinates. Vary the radius quadratically and ease the
/// angle at both ends so the tangent lines up with each function's spoke.
/// Short cubic sections approximate the polar curve even on a half-turn.
pub(super) fn bend(r: f64, from: f64, to: f64, middle: f64) -> String {
    let delta = turn(from, to);
    let depth = middle - r;
    let steps = (delta.abs() / 45.).ceil().max(2.) as usize;
    let sample = |t: f64| {
        let radius = r + 4. * depth * t * (1. - t);
        let angle = from + delta * t * t * (3. - 2. * t);
        let dr = 4. * depth * (1. - 2. * t);
        let da = delta.to_radians() * 6. * t * (1. - t);
        let Point(x, y) = polar(radius, angle);
        let Point(dx, dy) = polar(dr, angle);
        let k = 1. / (3. * steps as f64);
        let offset = |k: f64| Point(x + k * (dx - y * da), y + k * (dy + x * da));
        (offset(-k), offset(0.), offset(k))
    };
    let (_, start, mut out) = sample(0.);
    let mut path = format!("M{start}");
    for i in 1..=steps {
        let (into, point, tangent) = sample(i as f64 / steps as f64);
        write!(path, "C{out} {into} {point}").unwrap();
        out = tangent;
    }
    path
}
