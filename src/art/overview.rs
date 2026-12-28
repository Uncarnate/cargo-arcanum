//! A module shows either its children or its individual functions.
//! A parent owns the paths between children at every magnification.
mod inset;

use std::collections::BTreeMap;

use super::{
    Layers, chart, glyph, layout, margin,
    routes::{INNER, Routes},
    scope_color,
};
use crate::{
    source::{Atlas, Edge, Graph},
    svg::*,
};

pub fn draw(
    s: &mut Svg,
    atlas: &Atlas,
    graph: &Graph<'_>,
    canvas: Canvas,
    layers: Option<&mut Layers>,
) {
    let (width, height) = canvas.dimensions();
    margin::frame(s, width / 2. - 21., height / 2. - 21.);
    let circles = atlas.groups.len();
    let cargo = atlas.groups.iter().all(|g| g.cargo.is_some());
    let unit = if atlas.groups.iter().any(|g| g.cargo == Some("package")) {
        "packages"
    } else if cargo {
        "crates"
    } else if circles == 1 {
        "circle"
    } else {
        "circles"
    };
    let summary = format!("{circles} {unit} · {}", super::summary(graph));
    s.group("summary", |s| {
        s.at(Point(0., 95. - height / 2.), 0., 1., |s| {
            s.identifier(&summary, 0., 408., 18., SILVER);
        });
    });
    legend(s, width, height, cargo);
    let disks = layout::constellation(atlas, canvas);
    margin::sky(s, &graph.bands(), canvas, &disks);

    let mut ends = chart::Terminals::new(atlas);
    s.group("plot", |s| {
        connect(s, atlas, graph, &disks, &mut ends, false);
        draw_circles(s, atlas, graph, &disks, ends, canvas, layers);
    });
}

// A nested layer contains only the insides of its circles. Their positions
// and the wires between them already belong to the enclosing map.
fn draw_circles(
    s: &mut Svg,
    atlas: &Atlas,
    graph: &Graph<'_>,
    disks: &[layout::Disk],
    ends: chart::Terminals,
    canvas: Canvas,
    mut layers: Option<&mut Layers>,
) {
    for (i, edges) in ends.internal.into_iter().enumerate() {
        let group = &atlas.groups[i];
        let disk = &disks[i];
        let order = &ends.orders[i];
        let part = graph.circle(&group.scope, order, edges);
        let children = &ends.leads[i];
        let cargo = group.cargo.is_some();
        s.at(disk.p, 0., disk.r / 100., |s| {
            s.module(
                &group.name,
                group.cargo.unwrap_or("module"),
                if cargo { 100. } else { 100. * INNER },
                group.functions,
                group.internal,
                |s| {
                    let color = scope_color(&group.path);
                    if cargo {
                        crate_frame(s, 100., color);
                    }
                    s.ring(100. * INNER, color, 1.4);
                    s.at(O, 0., 0.2 * INNER, |s| {
                        s.fine(|s| {
                            if let Some(leads) = children {
                                inset::draw(s, group, &part, canvas, leads, layers.as_deref_mut());
                            } else {
                                let ports: Vec<_> =
                                    order.iter().map(|&id| ends.ports[id]).collect();
                                chart::draw(s, &group.path, &part, Some(group));
                                chart::rim_ports(s, &part, &ports);
                            }
                        })
                    });
                },
            );
        });
    }
}

// A flat-sided frame fits in the space reserved around a circular chart.
// The call endpoints stay on the same rim as on a module.
fn crate_frame(s: &mut Svg, radius: f64, color: &str) {
    let point = |i: u32| polar(radius, f64::from(i) * 60.);
    s.group("crate-frame", |s| {
        s.path(
            format_args!(
                "M{}L{} {} {} {} {}Z",
                point(0),
                point(1),
                point(2),
                point(3),
                point(4),
                point(5)
            ),
            color,
            (radius * 0.018).max(1.4),
        );
        s.at(O, 0., radius / 100., |s| {
            s.repeat(6, 0., |s| {
                s.fill("M0 -97L3 -92 0 -88 -3 -92Z", GOLD);
            });
        });
    });
}

// Only the top-level modules need a separate group for the sidebar.
fn connect(
    s: &mut Svg,
    atlas: &Atlas,
    graph: &Graph<'_>,
    disks: &[layout::Disk],
    ends: &mut chart::Terminals,
    inset: bool,
) {
    // Plan one corridor per direction, then route every distinct function
    // pair through it. The count travels with the pair in its title.
    let mut traffic = BTreeMap::new();
    let mut degree = vec![0_usize; disks.len()];
    for edge in &graph.edges {
        let (a, from) = ends.slots[edge.from];
        let (b, to) = ends.slots[edge.to];
        if a == b {
            // Hand the local call to its circle while we already know
            // both spoke positions. Each edge is routed exactly once.
            ends.internal[a].push(Edge {
                from,
                to,
                count: edge.count,
            });
        } else {
            degree[a] += 1;
            degree[b] += 1;
            traffic.entry((a, b)).or_insert_with(Vec::new).push(edge);
        }
    }
    let routes = Routes::new(disks, &atlas.links);
    // The narrower of the two rims sets the pen size. A busy rim
    // carries many overlapping curves even when the other end is quiet.
    let pen = |i: usize| 0.70 * disks[i].r / (degree[i] as f64 + 24.);
    for (i, link) in atlas.links.iter().enumerate() {
        let from = &atlas.groups[link.from];
        let to = &atlas.groups[link.to];
        let mut calls = traffic.remove(&(link.from, link.to)).unwrap();
        calls.sort_by(|a, b| {
            let a = routes.order(i, ends.bearings(a));
            let b = routes.order(i, ends.bearings(b));
            a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1))
        });
        let spread = routes.spread(i, calls.len());
        let n = calls.len() as f64;
        let width = (1.1 / n.cbrt())
            .min(pen(link.from))
            .min(pen(link.to))
            .max(if inset { 0.85 } else { 0.002 });
        let mut strands = |s: &mut Svg| {
            for (k, edge) in calls.iter().enumerate() {
                let a = &graph.nodes[edge.from];
                let b = &graph.nodes[edge.to];
                let color = scope_color(a.scope());
                let t = (2. * k as f64 + 1.) / n - 1.;
                let ports = (ends.port(edge.from, false), ends.port(edge.to, true));
                let line = routes.strand(i, &spread, t, ports);
                ends.attach(disks, edge.from, (a.id, b.id), color, false, &line);
                ends.attach(disks, edge.to, (a.id, b.id), color, true, &line);
                s.trace((a.id, b.id), (&a.path, &b.path), edge.count, |s| {
                    s.path(line.path, color, width);
                });
            }
        };
        if inset {
            strands(s);
        } else {
            let sites = calls.iter().map(|edge| edge.count).sum();
            s.connection(&from.name, &to.name, sites, strands);
        }
    }
}

fn legend(s: &mut Svg, width: f64, height: f64, cargo: bool) {
    // The 324 × 76 key sits just clear of the corner ornament. Its contents
    // also fit the button that opens the viewer's guide, at any zoom.
    let key = |s: &mut Svg, x, y, label, icon: fn(&mut Svg)| {
        s.at(Point(x, y), 0., 0.63, icon);
        s.left_label(Point(x + 21., y), label, 15., SILVER);
    };
    s.at(Point(78. - width / 2., height / 2. - 106.), 0., 1., |s| {
        s.path("M7 0H317L324 7V69L317 76H7L0 69V7Z", DIM, 0.75);
        s.group("map-key", |s| {
            if cargo {
                key(s, 22., 16., "size by function count", |s| {
                    crate_frame(s, 15., MAUVE);
                    s.ring(12., MAUVE, 1.4);
                });
            } else {
                key(s, 22., 16., "size by function count", |s| {
                    s.circle(Point(-14., 0.), 8., MAUVE, 1.7);
                    s.circle(Point(11., 0.), 13., MAUVE, 1.7);
                });
            }
            key(s, 22., 38., "child modules", |s| {
                s.ring(14., MAUVE, 1.5);
                s.circle(Point(-5., 1.), 5., MAUVE, 1.2);
                s.circle(Point(5., -4.), 3., MAUVE, 1.2);
                s.circle(Point(5., 5.), 3., MAUVE, 1.2);
            });
            key(s, 22., 60., "one function", |s| {
                glyph::badge(s, O, 12., crate::source::Role::Function, "fn", BLUE)
            });
            key(s, 190., 60., "type and methods", |s| {
                s.path("M-18 -3Q0 -20 18 -3M-15 0Q0 -13 15 0", ROSE, 1.3);
                for x in [-7., 7.] {
                    s.circle(Point(x, 5.), 5., ROSE, 1.25);
                }
            });
            key(s, 190., 16., "caller to callee", |s| {
                s.dot(Point(-21., 0.), 2.7, PEACH);
                s.line(Point(-21., 0.), Point(18., 0.), PEACH, 1.3);
                s.fill("M22 0L12 -4 14 0 12 4Z", PEACH);
            });
            key(s, 190., 38., "internal calls", |s| {
                s.ring(14., TEAL, 1.5);
                s.ring(5., SILVER, 0.8);
                s.dot(Point(-10., 0.), 1.5, TEAL);
                s.path("M-10 0C-10 -11 10 -11 10 0", TEAL, 1.2);
                s.fill("M10 1L7 -3 10 -2 12 -4Z", TEAL);
            });
        });
    });
}
