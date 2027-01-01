//! Each miniature passes its exact landing points to the next level.
use super::{INNER, Layers, chart, connect, glyph, layout, scope_color};
use crate::{
    art::{
        diamond,
        routes::{Boundary, Lead, Port},
        star,
    },
    source::{Atlas, Graph, Group, Node},
    svg::*,
};

fn children(graph: &Graph<'_>, expand_modules: bool) -> Atlas {
    let mut children = Atlas::within(graph, Some(&graph.scope), expand_modules);
    // Keep every step of a navigable path. On a single sheet combine a
    // chain of wrappers so the first branching level is still visible.
    if expand_modules {
        return children;
    }
    while let [only] = children.groups.as_slice() {
        if only.kind == "type"
            || only.scope == children.scope
            || !only.declarations.is_empty()
            || graph.nodes.iter().all(|n| n.module == only.scope)
        {
            break;
        }
        children = Atlas::within(graph, Some(&only.scope), expand_modules);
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
    expand_modules: bool,
) {
    let children = children(graph, expand_modules);
    let suffix = children.scope.strip_prefix(&group.scope).unwrap_or("");
    let title = format!("{}{suffix}", group.name);
    chart::module_heading(s, &title, graph, group);

    let disks = layout::constellation(&children, canvas);
    let mut ends = chart::Terminals::new(&children);
    // Include the paths turning around the outermost circles.
    let radius = disks
        .iter()
        .map(|d| d.p.0.hypot(d.p.1) + d.r + 15.)
        .fold(0., f64::max);
    let scale = 370. / radius;
    s.at(O, 0., scale, |s| {
        s.fine(|s| {
            // The viewer needs this coordinate system even when the
            // only things to select are loose functions and their calls.
            s.group("inset", |s| {
                continuations(s, graph, &disks, &mut ends, leads, radius, scale);
                connect(s, &children, graph, &disks, &mut ends, true);
            });
            for (i, (child, disk)) in children.groups.iter().zip(&disks).enumerate() {
                if child.kind == "free" {
                    if let [edge] = ends.internal[i].as_slice() {
                        recursion(s, &graph.nodes[child.nodes[0]], disk, edge.count);
                    }
                    continue;
                }
                s.at(disk.p, 0., disk.r * INNER / 100., |s| {
                    s.fine(|s| {
                        s.miniature(&child.path, |s| miniature(s, child, graph, &ends.orders[i]))
                    });
                });
            }
        });
    });
    // Use the same coordinates as ordinary spokes for framing and picking.
    for (child, disk) in children.groups.iter().zip(&disks) {
        if child.kind == "free" {
            free_function(s, &graph.nodes[child.nodes[0]], disk, scale);
        }
    }
    if let Some(layers) = layers
        && children.groups.iter().any(|child| child.kind != "free")
    {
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
        // The viewer opens this layer inside the scaled inset above.
        s.smallest = s.smallest.min(detail.smallest * scale);
        let svg = detail.finish(&group.path, canvas, false);
        layers.circles.insert(
            group.path.clone(),
            miniz_oxide::deflate::compress_to_vec_zlib(svg.as_bytes(), 5),
        );
    }
}

// Keep the dot and arrow in the same group as the call. Its final path
// remains the centreline used for picking, highlighting and framing.
pub(super) fn endpoint(s: &mut Svg, disk: layout::Disk, p: Point, incoming: bool, color: &str) {
    let badge = disk.badge();
    if incoming {
        let Point(x, y) = p;
        let (dx, dy) = ((x - badge.p.0) * 0.24, (y - badge.p.1) * 0.24);
        let left = Point(x + dx - dy * 0.4, y + dy + dx * 0.4);
        let right = Point(x + dx + dy * 0.4, y + dy - dx * 0.4);
        let notch = Point(x + 0.73 * dx, y + 0.73 * dy);
        s.fill(format_args!("M{p}L{left} {notch} {right}Z"), color);
    } else {
        s.dot(p, 0.075 * badge.r, color);
    }
}

fn recursion(s: &mut Svg, node: &Node<'_>, disk: &layout::Disk, count: usize) {
    let badge = disk.badge();
    let Point(x, y) = badge.p;
    let point = |dx, dy| Point(x + dx * badge.r, y + dy * badge.r);
    let (from, to) = (point(0.45, 1.07), point(-0.45, 1.07));
    let (a, b) = (point(0.67, 1.6), point(-0.67, 1.6));
    let color = scope_color(node.scope());
    s.trace((node.id, node.id), (&node.path, &node.path), count, |s| {
        endpoint(s, *disk, from, false, color);
        endpoint(s, *disk, to, true, color);
        s.path(format_args!("M{from}C{a} {b} {to}"), color, 1.1);
    });
}

fn free_function(s: &mut Svg, node: &Node<'_>, disk: &layout::Disk, scale: f64) {
    let color = scope_color(node.scope());
    let badge = disk.badge();
    let centre @ Point(x, _) = Point(badge.p.0 * scale, badge.p.1 * scale);
    let radius = badge.r * scale;
    let r = disk.r * scale;
    // Keep the corners of a two-line name inside the disk the router
    // avoids. Scale its lettering with the available room on the disk.
    let top = disk.p.1 * scale - 0.60 * r;
    s.subject(&node.path, "member", r, |s| {
        let mut label = (0., 0.);
        s.spoke(|s| {
            glyph::badge(s, centre, radius, &node.item.name, color);
            if node.item.declared_pub() {
                s.at(centre, 40., radius / 100., |s| {
                    s.group("public", |s| {
                        diamond(s, Point(0., -100.), 10., 15., GOLD);
                    });
                });
            }
            s.at(Point(x, top), 0., 1., |s| {
                let scale = (r / 72.).min(2.25);
                label = s.spoke_label(&node.item.name, 1.2 * r, 0.4 * r, scale, color);
            });
        });
        let (em, width) = label;
        s.wave(
            Point(x - width / 2., top),
            Point(x + width / 2., top),
            color,
            0.10 * r,
            em,
            2. * radius,
        );
        s.hit_function(centre, radius, top, width);
    });
}

fn continuations(
    s: &mut Svg,
    graph: &Graph<'_>,
    disks: &[layout::Disk],
    ends: &mut chart::Terminals,
    leads: &[Lead],
    radius: f64,
    scale: f64,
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
        let port = ends.inner_port(index, lead.incoming);
        let line = routes.strand(
            disk,
            port,
            polar(500. / scale, lead.angle),
            polar(radius, lead.angle),
            lead.incoming,
        );
        ends.attach(disks, index, lead.pair, lead.color, lead.incoming, &line);
        s.lead(lead.pair, opacity, |s| {
            if matches!(port, Port::Free { .. }) {
                let p = if lead.incoming { line.end } else { line.start };
                endpoint(s, disks[disk], p, lead.incoming, lead.color);
            }
            s.path(&line.path, lead.color, 0.92);
        });
    }
}

fn miniature(s: &mut Svg, child: &Group, graph: &Graph<'_>, order: &[usize]) {
    let color = scope_color(&child.scope);
    super::frame(s, child, graph, 100. / INNER, color);
    s.ring(100., color, 2.2);
    s.ring(96., SILVER, 0.7);
    let mark = s.define(|s| glyph::sigil(s, &child.name, color));
    s.inscription(&child.name, chart::TITLE_RADIUS / 5., 23., color, |s| {
        s.stamp(&mark)
    });
    s.letter(
        &chart::caption(child, graph, format!("{} fn", child.functions)),
        -chart::TITLE_RADIUS / 5.,
        133.,
        22.,
        SILVER,
    );
    for x in [-67., 67.] {
        star(s, Point(x, 43.), 6., GOLD);
    }
    s.ring(36., SILVER, 0.7);
    s.at(O, 0., 31. / 11., |s| s.stamp(&mark));
    if child.kind == "type" && child.functions == 0 {
        // A compass around the sigil, with no strokes to mistake for methods.
        s.repeat(4, 0., |s| {
            s.path("M-32 -32Q-12 -35 0 -59Q12 -35 32 -32", color, 1.4);
            star(s, Point(0., -45.), 3.5, GOLD);
        });
    }
    let n = child.slots() as f64;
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
