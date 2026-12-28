//! Each mark fits a disk of radius ten. The operator alphabet is drawn by
//! hand. The spelling of an identifier determines its geometry.

use crate::{source::Role, svg::*};

fn glyph(s: &mut Svg, role: Role, name: &str, c: &str) {
    use Role::*;
    let pen = |s: &mut Svg, d| s.path(d, c, 1.05);
    match role {
        Loop => pen(
            s,
            "M0 -7C10 -7 10 7 0 7S-7 -3 0 -3Q6 -2 0 3M-3 0L0 3 2 0M0 -9V-5",
        ),
        Branch | Arm => pen(s, "M0 9V1L-6 -5V-8M0 1L6 -5V-8M0 -2L-2 -5 0 -8 2 -5Z"),
        Literal => {
            s.path("M0 -8L5 0 0 8 -5 0ZM-8 0H-5M5 0H8", c, 0.9);
            s.dot(O, 1.55, c);
        }
        Operator => match name {
            "%" | "%=" => {
                s.fill("M6 -8L1.25 0 -6 8 -1.25 0Z", c);
                for p in [Point(-3.9, -4.2), Point(3.9, 4.2)] {
                    s.circle(p, 2.6, c, 0.9);
                    s.dot(p, 0.8, c);
                }
            }
            "/" | "/=" => pen(s, "M-5 8L5 -8M-6 4L-1 7M6 -4L1 -7"),
            "+" | "+=" => pen(s, "M0 -9V9M-7 -2H7M-4 5H4"),
            "-" | "-=" => pen(s, "M-7 -3V3M7 -3V3M-7 0H7M0 0V6"),
            "*" | "*=" => pen(s, "M-6 4L6 -4M-6 -4L6 4M0 9V-9M-2 -7H2"),
            "<" | "<=" => pen(s, "M4 -8L-5 0 4 8M1 2V-2M4 3V-3"),
            ">" | ">=" => pen(s, "M-4 -8L5 0 -4 8M-1 2V-2M-4 3V-3"),
            "=" | "==" | "!=" => {
                pen(s, "M-6 4V-4M6 4V-4M-6 2H6M-6 -2H6");
                match name {
                    "!=" => pen(s, "M-3 8L3 -8"),
                    "==" => pen(s, "M-3 -5L0 -8 3 -5M-3 5L0 8 3 5"),
                    _ => s.dot(Point(0., 5.), 1.1, c),
                }
            }
            "?" => {
                pen(s, "M-4 -4C-4 -11 6 -9 4 -4Q4 -2 0 0V4M-3 1H3");
                s.dot(Point(0., 7.), 1.35, c);
            }
            "&" | "&mut" => {
                pen(
                    s,
                    "M6 7C3 6 -5 -3 -3 -6C1 -12 7 -5 0 -2C-9 2 -6 11 1 6Q5 3 5 -1",
                );
                if name == "&mut" {
                    pen(s, "M2 -1H8M5 -4V2");
                }
            }
            ".." | "..=" => {
                pen(s, "M-4 0H4M-3 -3H3");
                s.circle(Point(-6., 0.), 2., c, 0.95);
                s.circle(Point(6., 0.), 2., c, 0.95);
                if name == "..=" {
                    s.dot(Point(6., 0.), 1., c);
                }
            }
            "!" => {
                pen(s, "M0 -9L2 -5 0 3 -2 -5ZM-4 -2H4");
                s.dot(Point(0., 7.), 1.45, c);
            }
            "|…|" => pen(s, "M-4 -7V7M4 -7V7M-7 -4L0 4 7 -4"),
            "||" => pen(s, "M-4 -8V8M4 -8V8M-6 0H6"),
            "&&" => pen(s, "M-6 6L0 -7 6 6M-6 -6L0 7 6 -6"),
            "return" => pen(s, "M6 -7V0Q6 4 1 4H-6L-2 8M-6 4L-2 0"),
            "break" => pen(s, "M-4 -7V-1L4 -7M4 7V1L-4 7"),
            "continue" => pen(s, "M-7 6L-1 0 -7 -6M-1 6L5 0 -1 -6M7 6V-6"),
            "await" => pen(s, "M-6 -7H6L-5 7H5L-6 -7M-3 -4H3M-2 4H2"),
            _ => name_seal(s, name, c),
        },
        _ => name_seal(s, name, c),
    }
}

/// A call always ends beside an upright version of the same name sigil.
pub fn badge(s: &mut Svg, p: Point, radius: f64, role: Role, name: &str, color: &str) {
    s.at(p, 0., radius / 12., |s| {
        s.fine(|s| {
            s.ring(12., color, 1.15);
            s.group("sigil", |s| glyph(s, role, name, color));
        })
    });
}

/// Each name turns the axis and gives the two sides their own strokes.
/// No dependence on position, colour or the size of the surrounding map.
pub fn name_seal(s: &mut Svg, name: &str, c: &str) {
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
