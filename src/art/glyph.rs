//! Each name has its own sigil, drawn in a disk of radius ten.
use crate::svg::*;

/// A call always ends beside an upright version of the same name sigil.
pub fn badge(s: &mut Svg, p: Point, radius: f64, name: &str, color: &str) {
    s.at(p, 0., radius / 12., |s| {
        s.fine(|s| {
            s.ring(12., color, 1.15);
            s.group("sigil", |s| sigil(s, name, color));
        })
    });
}

/// Each name turns the axis and gives the two sides their own strokes.
/// No dependence on position, colour or the size of the surrounding map.
pub fn sigil(s: &mut Svg, name: &str, c: &str) {
    // An ordinal distinguishes declarations in a path, not in the name.
    let spelling = match name.rsplit_once('@') {
        Some((base, n)) if n.parse::<usize>().is_ok() => base,
        _ => name,
    };
    let mut seed = spelling
        .bytes()
        .fold(29u32, |v, b| v.wrapping_mul(113).wrapping_add(u32::from(b)));
    // Use a separate digit for each choice so a change in angle doesn't
    // also force a particular stroke or terminal.
    let mut next = |choices: u32| {
        let digit = seed % choices;
        seed /= choices;
        digit
    };
    let angle = f64::from(next(6)) * 30.;
    s.at(O, angle, 1., |s| {
        s.line(Point(0., -7.), Point(0., 7.4), c, 0.86);
        s.circle(Point(0., -8.), 1.14, c, 0.66);
        s.path("M-2.4 7.6H2.4", c, 0.85);
        for side in [1., -1.] {
            let height = f64::from(next(3)) * 2.2 - 2.4;
            let joint = f64::from(next(3)) * 2.5 - 2.8;
            let tip = Point(6.2, height);
            s.reflect(side, 1., |s| {
                let a = Point(0., joint - 3.);
                let b = Point(0., joint + 3.);
                let mid = Point(4.3, height);
                match next(4) {
                    0 => s.path(format_args!("M{a}L{mid} {b}"), c, 0.85),
                    1 => s.path(
                        format_args!("M{a}Q{} {b}", Point(9., height * 2. - joint)),
                        c,
                        0.85,
                    ),
                    2 => s.path(format_args!("M{a}L{tip} {b}"), c, 0.85),
                    _ => s.path(format_args!("M{a}L{mid} {b}M{mid}H0"), c, 0.85),
                }
                if next(2) == 0 {
                    s.circle(tip, 1.4, c, 0.77);
                } else {
                    s.dot(tip, 1., c);
                }
                let cross = Point(3.5, if height < 0. { 5. } else { -5. });
                super::star(s, cross, 1.8, c);
            });
        }
    });
}
