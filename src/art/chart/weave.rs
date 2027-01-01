//! The same fan of lines surrounds the name on every full chart.
//! It borrows its inks from the spokes and its shape from the code.
use crate::{
    art::{diamond, star},
    source::Graph,
    svg::*,
};

pub(super) fn draw(s: &mut Svg, color: &str, inks: &[&str], graph: &Graph<'_>) {
    // Fold large rings by halves. Only the ornament is sampled, never
    // the spokes or the call graph. A bare item still has a compass.
    let mut points = inks.len().max(4);
    while points > 12 {
        points = points.div_ceil(2);
    }
    let count = inks.len();
    let unit = if count == 1 { "spoke" } else { "spokes" };
    s.description(format_args!(
        "The central pattern echoes {count} {unit} in {points} points. Loops, calls and branches bend the lines."
    ));
    let threads = count.min(24);
    let width = (6. / threads.max(1) as f64).clamp(0.29, 0.85);
    let half = 180. / points as f64;
    let at = |r, fraction| polar(r, half * fraction);
    let span = (half.to_radians().sin() * 63.).min(28.);

    // Bend the two handles of each cubic in opposite directions.
    // Average per body so a large module retains its own silhouette.
    let bodies = graph.nodes.len().max(1) as f64;
    let mut sweep = 0.;
    let mut fold = 0.;
    for node in &graph.nodes {
        let flow = node.item.flow();
        sweep += 1.8 * f64::from(flow.loops) + 0.04 * f64::from(flow.calls);
        fold += 0.11 * f64::from(flow.branches);
    }
    // A resolved self-call bends the other handle instead.
    for edge in graph.edges.iter().filter(|e| e.from == e.to) {
        sweep -= 0.04 * edge.count as f64;
        fold += 1.4 * edge.count as f64;
    }
    let sweep = (sweep / bodies).min(2.);
    let fold = (fold / bodies).min(1.65);

    s.ring(32., color, 0.68);
    s.ring(35., SILVER, 0.49);
    s.ring(98., DIM, 0.48);
    s.repeat(points, 0., |s| {
        for side in [-1., 1.] {
            s.reflect(side, 1., |s| {
                for i in 0..threads {
                    let t = (i as f64 + 0.25) / threads as f64;
                    let Point(x, y) = at(38. + 6. * t, -1. + 0.75 * t);
                    let a = Point(x, y.min(-36.));
                    let b = Point(span * (sweep - 0.2 + 1.4 * t), -42. - 20. * t);
                    let c = Point(span * (0.75 - fold - 2.6 * t), -72. - 17. * t);
                    let d = at(94. - 25. * t, 0.);
                    let ink = inks[i * inks.len() / threads];
                    s.path(format_args!("M{a}C{b} {c} {d}"), ink, width);
                }
                let tip = at(85., 1.);
                let p = at(58., 0.95);
                let q = at(71., 0.26);
                s.path(format_args!("M0 -94L{p}L{q}L{tip}"), color, 0.72);
                s.path(
                    format_args!("M0 -98L{} {}", at(58., 0.76), at(45., 1.)),
                    SILVER,
                    0.47,
                );
                s.dot(at(92., 0.45), 1.05, color);
            });
        }
        let p = at(74., 1.);
        s.circle(p, 7.5, color, 0.65);
        star(s, p, 6., GOLD);
        s.at(at(92., 1.), half, 1., |s| diamond(s, O, 1.6, 6., color));
        diamond(s, Point(0., -87.), 2.2, 10., GOLD);
        star(s, Point(0., -44.), 4.5, GOLD);
        s.dot(at(38., 1.), 1., GOLD);
    });
}
