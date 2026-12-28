//! Each miniature passes its exact landing points to the next level.
use super::{INNER, Layers, chart, connect, glyph, layout, scope_color};
use crate::{
    art::{
        routes::{Boundary, Lead},
        star,
    },
    source::{Atlas, Graph, Group},
    svg::*,
};

fn children(graph: &Graph<'_>) -> Atlas {
    // Compress a chain of single-child wrappers into one inscription.
    // Each step stays searchable in the navigation index.
    let mut children = Atlas::new(graph);
    while let [only] = children.groups.as_slice() {
        if only.scope == children.scope || graph.nodes.iter().all(|n| n.module == only.scope) {
            break;
        }
        children = Atlas::within(graph, &only.scope);
    }
    children
}

pub(super) fn draw(
    s: &mut Svg,
    group: &Group,
    graph: &Graph<'_>,
    canvas: Canvas,
    leads: &[Lead],
    layers: Option<&mut Layers>,
) {
    let children = children(graph);
    let suffix = children.scope.strip_prefix(&group.scope).unwrap_or("");
    let title = format!("{}{suffix}", group.name);
    chart::module_heading(s, &title, graph, scope_color(&group.path), 72);

    let disks = layout::constellation(&children, canvas);
    let mut ends = chart::Terminals::new(&children);
    // Include the paths turning around the outermost circles.
    let radius = disks
        .iter()
        .map(|d| d.p.0.hypot(d.p.1) + d.r + 15.)
        .fold(0., f64::max);
    s.at(O, 0., 370. / radius, |s| {
        s.fine(|s| {
            continuations(s, graph, &disks, &mut ends, leads, radius);
            connect(s, &children, graph, &disks, &mut ends, true);
            for ((child, disk), order) in children.groups.iter().zip(&disks).zip(&ends.orders) {
                s.at(disk.p, 0., disk.r * INNER / 100., |s| {
                    s.fine(|s| s.miniature(&child.path, |s| miniature(s, child, graph, order)));
                });
            }
        });
    });
    if let Some(layers) = layers {
        let mut detail = Svg::new(Theme::Mocha);
        super::draw_circles(
            &mut detail,
            &children,
            graph,
            &disks,
            ends,
            canvas,
            Some(layers),
        );
        let svg = detail.finish(&group.path, canvas, false);
        layers.insert(
            group.path.clone(),
            miniz_oxide::deflate::compress_to_vec_zlib(svg.as_bytes(), 5),
        );
    }
}

fn continuations(
    s: &mut Svg,
    graph: &Graph<'_>,
    disks: &[layout::Disk],
    ends: &mut chart::Terminals,
    leads: &[Lead],
    radius: f64,
) {
    if leads.is_empty() {
        return;
    }
    let local: std::collections::BTreeMap<_, _> = graph
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id, i))
        .collect();
    let opacity = 0.47 * (85. / leads.len() as f64).sqrt().min(1.);
    let routes = Boundary::new(disks);
    for lead in leads {
        let id = if lead.incoming {
            lead.pair.1
        } else {
            lead.pair.0
        };
        let index = local[&id];
        let disk = ends.slots[index].0;
        let line = routes.strand(
            disk,
            ends.bearing(index).angle(lead.incoming),
            polar(radius * 500. / 370., lead.angle),
            polar(radius, lead.angle),
            lead.incoming,
        );
        ends.attach(disks, index, lead.pair, lead.color, lead.incoming, &line);
        s.lead(lead.pair, opacity, &line.path, lead.color);
    }
}

fn miniature(s: &mut Svg, child: &Group, graph: &Graph<'_>, order: &[usize]) {
    let color = scope_color(&child.path);
    if child.cargo.is_some() {
        super::crate_frame(s, 100. / INNER, color);
    }
    s.ring(100., color, 2.2);
    s.ring(96., SILVER, 0.7);
    s.inscription(&child.name, chart::TITLE_RADIUS / 5., 153., 23., color);
    s.letter(
        &format!("{} fn", child.functions),
        -chart::TITLE_RADIUS / 5.,
        133.,
        22.,
        SILVER,
    );
    for x in [-67., 67.] {
        star(s, Point(x, 43.), 6., GOLD);
    }
    s.ring(36., SILVER, 0.7);
    s.at(O, 0., 31. / 11., |s| {
        glyph::name_seal(s, &child.name, color)
    });
    let n = order.len() as f64;
    for (i, &index) in order.iter().enumerate() {
        let node = &graph.nodes[index];
        if !node.item.is_function() {
            continue;
        }
        let angle = (i as f64 + 0.5) * 360. / n;
        let len = (node.item.name.chars().count() as f64 / 24.).min(1.);
        let color = scope_color(node.scope());
        s.ray(
            node.id,
            &node.path,
            polar(41., angle),
            polar(48. + 15. * len, angle),
            color,
            (133. / n).min(3.),
        );
    }
}
