//! Celestial marginalia for the space beyond the main instrument.
use super::{diamond, glyph, layout::Disk, star};
use crate::svg::*;

/// Keep the full path in one straight run of live text. The sigil and
/// the central inscription use the same short name as the parent map.
pub fn heading(s: &mut Svg, name: &str, canvas: Canvas) {
    let y = -canvas.dimensions().1 / 2. + 58.;
    s.group("heading", |s| {
        s.at(Point(25., y), 0., 1., |s| {
            let width = s.heading(name, 0., 735., 47., GOLD);
            s.at(Point(-width / 2. - 33., 0.), 0., 2.1, |s| {
                glyph::sigil(s, name.rsplit("::").next().unwrap(), GOLD);
            });
        });
    });
}

pub fn draw(
    s: &mut Svg,
    bands: &[u32; 32],
    weight: usize,
    canvas: Canvas,
    centre: impl FnOnce(&mut Svg),
) {
    let (width, height) = canvas.dimensions();
    sky(s, bands, canvas, &[]);
    match canvas {
        Canvas::Square => {}
        Canvas::Poster => {
            terminals(s, 0., 550., 0.52, weight);
            frame(s, width / 2. - 19., height / 2. - 19.);
        }
        Canvas::Wallpaper => {
            terminals(s, -90., 646., 1.24, weight);
        }
    }
    // A poster has enough headroom above the sun. Elsewhere move the
    // whole instrument, including its hit regions, below the heading.
    if canvas == Canvas::Poster {
        centre(s);
    } else {
        s.at(Point(0., 38.), 0., 0.91, centre);
    }
}

/// Small points of light in the corners. The bits of each token band
/// control only its own stars. The large geometry never depends on these.
pub(super) fn sky(s: &mut Svg, bands: &[u32; 32], canvas: Canvas, disks: &[Disk]) {
    let (width, height) = canvas.dimensions();
    let count = if canvas == Canvas::Square { 2 } else { 3 };
    for (i, &band) in bands.iter().enumerate() {
        let mut bits = band ^ (i as u32 + 1).wrapping_mul(0x9e3779b9);
        bits = bits.max(1);
        let mut sample = || {
            bits ^= bits << 13;
            bits ^= bits >> 17;
            bits ^= bits << 5;
            f64::from(bits) / f64::from(u32::MAX)
        };
        let mut remaining = count;
        for _ in 0..128 {
            let p = Point(
                (sample() - 0.5) * (width - 106.),
                (sample() - 0.5) * (height - 106.),
            );
            let (x, y) = (p.0.abs(), p.1.abs());
            if x.hypot(y) < 485.
                || (p.1 < 100. - height / 2. && x < 440.)
                || (canvas == Canvas::Poster && p.1 > height / 2. - 110. && x < 440.)
                || (!disks.is_empty() && y > height / 2. - 110.)
                || disks
                    .iter()
                    .any(|d| (p.0 - d.p.0).hypot(p.1 - d.p.1) < d.r + 13.)
                || x < 130.
                || y < 130.
                || (canvas == Canvas::Poster && (y - 550.).abs() < 27. && x < 210.)
                || (canvas == Canvas::Wallpaper && (x - 646.).abs() < 38.)
            {
                continue;
            }
            let size = sample();
            if size > 0.9 {
                star(s, p, 4. + 54. * (size - 0.9), GOLD);
            } else {
                s.dot(p, 0.6 + size, if i % 3 == 0 { BLUE } else { DIM });
            }
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}

fn terminals(s: &mut Svg, angle: f64, r: f64, scale: f64, weight: usize) {
    let rays = 12 + weight.ilog2() as usize;
    for (bearing, day) in [(angle, true), (angle + 180., false)] {
        s.at(polar(r, bearing), bearing, scale, |s| {
            s.ring(51., SILVER, 0.95);
            s.ring(55., GOLD, 0.75);
            if day {
                s.ring(27., GOLD, 1.65);
                s.ring(23., GOLD, 0.6);
                star(s, O, 14., GOLD);
                s.repeat(rays, 0., |s| {
                    diamond(s, polar(39., 0.), 1.9, 10., GOLD);
                    let a = 180. / rays as f64;
                    s.line(polar(32., a), polar(43., a), GOLD, 0.8);
                });
            } else {
                s.fill("M0 -37A37 37 0 1 0 24 28A39 39 0 0 1 0 -37Z", SILVER);
                star(s, Point(16., -2.), 12., BLUE);
                s.dot(Point(26., -19.), 1.65, GOLD);
                s.dot(Point(7., 15.), 1.3, GOLD);
            }
            s.repeat(8, 0., |s| {
                s.arc(65., 3., 42., SILVER, 0.7);
                s.dot(polar(65., 0.), 2., GOLD);
                diamond(s, polar(65., 22.5), 1.9, 5., GOLD);
            });
            for dir in [-1., 1.] {
                s.reflect(dir, 1., |s| {
                    s.line(Point(67., 0.), Point(354., 0.), SILVER, 0.65);
                    s.path("M70 0Q103 -18 211 0Q103 18 70 0Z", GOLD, 0.8);
                    s.path("M79 0L98 -19L211 0L98 19Z", SILVER, 0.8);
                    diamond(s, Point(98., 0.), 5., 12., GOLD);
                    s.circle(Point(219., 0.), 8., SILVER, 0.85);
                    star(s, Point(219., 0.), 7., GOLD);
                    diamond(s, Point(281., 0.), 28., 3.5, GOLD);
                    s.dot(Point(360., 0.), 2.2, GOLD);
                });
            }
            for a in [0., 180.] {
                s.at(O, a, 1., |s| {
                    s.line(polar(67., 0.), polar(116., 0.), DIM, 0.8);
                    s.path("M0 -70L4 -84L0 -105L-4 -84Z", GOLD, 1.);
                    s.dot(polar(121., 0.), 1.7, SILVER);
                });
            }
        });
    }
}

pub(super) fn frame(s: &mut Svg, w: f64, h: f64) {
    // The viewer fits the two straight rules in each quarter to the
    // exported sheet, keeping the corner engraving at its original size.
    s.group("sheet-frame", |s| {
        for x in [-1., 1.] {
            for y in [-1., 1.] {
                s.reflect(x, y, |s| {
                    s.line(Point(w, 0.), Point(w, h - 50.), DIM, 0.65);
                    s.line(Point(0., h), Point(w - 50., h), DIM, 0.65);
                    s.at(Point(w, h), 0., 1., |s| {
                        s.path(
                            "M0 -64L-10 -54V-32Q-10 -10 -32 -10H-54L-64 0M0 -50Q-44 -44 -50 0",
                            GOLD,
                            0.9,
                        );
                        s.path("M0 -50V0H-50M-2 -12L-12 -2", DIM, 0.65);
                        star(s, Point(-15., -15.), 8., GOLD);
                    });
                });
            }
        }
    });
}
