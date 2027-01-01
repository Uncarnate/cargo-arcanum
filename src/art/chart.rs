//! A circular call graph. Functions occupy spokes, their enclosing scopes
//! occupy contiguous arcs, and each directed link runs between two ports.
mod weave;

use super::{
    curve, diamond, glyph, layout,
    routes::{self, Lead, Port, Strand},
    scope_color, star,
};
use crate::{
    source::{Atlas, Edge, Graph, Group, Item, TypeInfo},
    svg::*,
};
use std::collections::BTreeSet;

const RIM: f64 = 449.;
pub(super) const TITLE_RADIUS: f64 = 413.;
const MODULE_RIM: f64 = 377.;
const BAND: f64 = 28.;

/// The inner and outer ports of a function occupy the same two bearings.
/// Outgoing calls leave clockwise of the spoke. Incoming calls land just
/// counterclockwise of it, even when both use the same corridor.
#[derive(Clone, Copy)]
pub(super) struct Bearing {
    mid: f64,
    offset: f64,
}
impl Bearing {
    pub fn new(slot: usize, n: usize) -> Self {
        let step = 360. / n as f64;
        Self {
            mid: (slot as f64 + 0.5) * step,
            offset: (step * 0.18).min(1.8),
        }
    }
    pub fn outgoing(self) -> f64 {
        self.mid + self.offset
    }
    pub fn incoming(self) -> f64 {
        self.mid - self.offset
    }
    pub fn angle(self, incoming: bool) -> f64 {
        if incoming {
            self.incoming()
        } else {
            self.outgoing()
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Ports {
    incoming: Option<&'static str>,
    outgoing: bool,
}

/// A miniature and its full circle share slots, ports and rim crossings.
pub(super) struct Terminals {
    pub orders: Vec<Vec<usize>>,
    // Free functions face the call instead of occupying a fixed spoke.
    counts: Vec<Option<usize>>,
    // Node in this graph -> (circle, local spoke).
    pub slots: Vec<(usize, usize)>,
    pub internal: Vec<Vec<Edge>>,
    pub ports: Vec<Ports>,
    pub leads: Vec<Option<Vec<Lead>>>,
}

impl Terminals {
    pub fn new(atlas: &Atlas) -> Self {
        let orders: Vec<_> = atlas.groups.iter().map(layout::detail_order).collect();
        let n = orders.iter().map(Vec::len).sum();
        let mut slots = vec![(0, 0); n];
        for (disk, order) in orders.iter().enumerate() {
            for (slot, &id) in order.iter().enumerate() {
                slots[id] = (disk, slot);
            }
        }
        Self {
            slots,
            counts: atlas
                .groups
                .iter()
                .map(|group| (group.kind != "free").then(|| group.slots()))
                .collect(),
            internal: orders.iter().map(|_| Vec::new()).collect(),
            ports: vec![Ports::default(); n],
            leads: atlas
                .groups
                .iter()
                .map(|group| group.shows_children.then(Vec::new))
                .collect(),
            orders,
        }
    }

    fn bearing(&self, id: usize) -> Option<Bearing> {
        let (disk, slot) = self.slots[id];
        self.counts[disk].map(|n| Bearing::new(slot, n))
    }

    pub fn bearings(&self, edge: &Edge) -> (f64, f64) {
        (
            self.bearing(edge.from).map_or(0., Bearing::outgoing),
            self.bearing(edge.to).map_or(0., Bearing::incoming),
        )
    }

    pub fn port(&self, id: usize, incoming: bool) -> Port {
        if self.leads[self.slots[id].0].is_some() {
            Port::Rim
        } else {
            self.inner_port(id, incoming)
        }
    }

    pub fn inner_port(&self, id: usize, incoming: bool) -> Port {
        match self.bearing(id) {
            Some(bearing) => Port::Spoke(bearing.angle(incoming)),
            None => Port::Free { incoming },
        }
    }

    pub fn attach(
        &mut self,
        disks: &[layout::Disk],
        id: usize,
        pair: (usize, usize),
        color: &'static str,
        incoming: bool,
        line: &Strand,
    ) {
        let disk = self.slots[id].0;
        if let Some(leads) = &mut self.leads[disk] {
            let point = if incoming { line.end } else { line.start };
            leads.push(Lead {
                pair,
                color,
                incoming,
                angle: routes::angle(disks[disk], point),
            });
        } else if incoming {
            // Several colours can share a single arrow. In that case
            // carry the silver of the arrow down to the spoke.
            let port = &mut self.ports[id];
            port.incoming = Some(match port.incoming {
                Some(previous) if previous != color => SILVER,
                _ => color,
            });
        } else {
            self.ports[id].outgoing = true;
        }
    }
}

/// The constellation and the focused item use the same function chart.
/// Only their enclosing bands and navigation targets differ.
pub(super) fn draw(s: &mut Svg, name: &str, graph: &Graph<'_>, module: Option<(&Group, &[Ports])>) {
    let n = module.map_or(graph.nodes.len(), |(group, _)| group.slots());
    // A chart focused on a function repeats the colour and sigil of
    // its spoke, even when the heading includes a disambiguating suffix.
    let (title, color, summary) = if let Some((group, _)) = module {
        let color = module_heading(s, &group.name, graph, group);
        (group.name.as_str(), color, None)
    } else {
        function_rim(s, graph, n);
        let focused = graph
            .nodes
            .iter()
            .find(|n| n.path == graph.scope && n.item.is_function());
        let (title, scope) = match focused {
            Some(node) => (node.item.name.as_str(), node.scope()),
            None => (name.rsplit("::").next().unwrap(), graph.scope.as_str()),
        };
        (title, scope_color(scope), Some(super::summary(graph)))
    };
    let draw_centre = |s: &mut Svg, radius, inks: &[&str]| {
        centre(s, title, radius, color, summary.as_deref(), inks, graph);
    };
    if graph.nodes.is_empty() || (graph.nodes.len() == 1 && !graph.nodes[0].item.is_function()) {
        if let Some((group, _)) = module {
            let count = group.declarations.len() as f64;
            let step = (360. / count.max(1.)).min(48.);
            declarations(s, group, graph, -step * count / 2., step);
        }
        draw_centre(s, 254., &[]);
        return;
    }
    let step = 360. / n as f64;
    let (labels, rim) = if let Some((group, _)) = module {
        (module_bands(s, group, graph, step), MODULE_RIM)
    } else {
        (scope_bands(s, graph, step), RIM)
    };
    // A type sits one level deeper than the module. With only a few
    // methods we can move the sigils inward and spend that space on names.
    let (length, lettering) = if n <= 16 && module.is_some_and(|(group, _)| group.kind == "type") {
        (236., 1.7)
    } else if n <= 16 {
        (145., 1.)
    } else {
        (110., 1.)
    };
    let ports = (labels - length * (rim / RIM)).min(293.);
    let chord = ports * step.to_radians();
    let pen = (chord / 14.).min(1.);
    let hub = if graph.edges.iter().all(|e| e.from == e.to) {
        ports * 0.74
    } else if graph.edges.len() < 20 {
        ports * 0.57
    } else {
        ports * 0.47
    };
    if n <= 16 {
        s.repeat(n, 0., |s| meridian(s, ports, labels, step));
    }
    let colours: Vec<_> = graph
        .nodes
        .iter()
        .map(|node| scope_color(node.scope()))
        .collect();
    draw_centre(s, hub, &colours);
    let mut inside = vec![Ports::default(); n];
    let density = if graph.edges.len() > 100 { 0.63 } else { 1.24 };
    let ink = if module.is_some() { 1.8 } else { 1. };
    let width = pen * density * ink;
    for edge in &graph.edges {
        let (a, b) = (edge.from, edge.to);
        inside[b].incoming = Some(colours[a]);
        inside[a].outgoing = true;
        let start = Bearing::new(a, n).outgoing();
        let end = Bearing::new(b, n).incoming();
        let draw = |s: &mut Svg| {
            if a == b {
                loopback(s, ports, (start, end), colours[a], width);
            } else {
                link(s, (ports, hub), (start, end), colours[a], width);
            }
        };
        let (from, to) = (&graph.nodes[a], &graph.nodes[b]);
        if module.is_some() {
            s.trace((from.id, to.id), (&from.path, &to.path), edge.count, draw);
        } else {
            s.connection(&from.path, &to.path, edge.count, draw);
        }
    }
    let size = if n <= 16 { 1.35 } else { 1. } * pen;
    for (i, node) in graph.nodes.iter().enumerate() {
        let bearing = Bearing::new(i, n);
        let color = colours[i];
        let kind = if !node.item.is_function() {
            "empty"
        } else if module.is_some() {
            "member"
        } else {
            "function"
        };
        let tip = s.subject(&node.path, kind, 0., |s| {
            if let Some(header) = node.implementation() {
                s.description(header);
            }
            if inside[i].incoming.is_some() {
                let a = bearing.incoming();
                s.port("to", node.id, |s| {
                    s.at(polar(ports, a), a, size, |s| {
                        s.fill("M0 -5L-2.5 3 0 1 2.5 3Z", SILVER);
                    })
                });
            }
            if inside[i].outgoing {
                s.port("from", node.id, |s| {
                    s.dot(polar(ports, bearing.outgoing()), 1.85 * size, color)
                });
            }
            spoke(
                s,
                node.item,
                (ports, labels),
                bearing.mid,
                step,
                lettering,
                color,
            )
        });
        if let Some((_, outside)) = module {
            rim_port(s, node.id, bearing, outside[i], color, tip);
        }
    }
}

// Use one marker per function and direction even for a hundred callers.
// The edge of the map circle is 500 units in chart coordinates.
fn rim_port(s: &mut Svg, id: usize, bearing: Bearing, ports: Ports, color: &str, tip: f64) {
    let size = (bearing.offset / 0.84).min(1.);
    // Leave a little air above the actual name, including when the
    // viewer replaces it with a stroke of the same length.
    let guide = |s: &mut Svg, radius: f64, angle: f64, ink: &str| {
        let end = tip + 5.;
        let bend = (radius - end) * 0.42;
        s.guide(
            format_args!(
                "M{}C{} {} {}",
                polar(radius, angle),
                polar(radius - bend, angle),
                polar(end + bend, bearing.mid),
                polar(end, bearing.mid)
            ),
            ink,
            1.45 * size,
        );
    };
    if ports.outgoing {
        s.port("out", id, |s| {
            let a = bearing.outgoing();
            s.line(polar(480., a), polar(500., a), color, 2.5 * size);
            guide(s, 480., a, color);
            s.dot(polar(480., a), 5.8 * size, color);
        });
    }
    if let Some(ink) = ports.incoming {
        s.port("in", id, |s| {
            let a = bearing.incoming();
            s.line(
                polar(476. + 11. * size, a),
                polar(500., a),
                SILVER,
                2.5 * size,
            );
            guide(s, 476., a, ink);
            s.at(polar(476., a), a + 180., size, |s| {
                s.fill("M0 0L-6 16 0 12 6 16Z", SILVER);
            });
        });
    }
}

fn scope_bands(s: &mut Svg, graph: &Graph<'_>, step: f64) -> f64 {
    let n = graph.nodes.len();
    let depth = graph
        .nodes
        .iter()
        .map(|node| node.path.matches("::").count())
        .max()
        .unwrap_or(0)
        .clamp(1, 3);
    let labels = RIM - depth as f64 * BAND;

    for level in 0..depth {
        let radius = RIM - BAND * level as f64;
        let mut start = 0;
        while start < n {
            let group = scope(&graph.nodes[start].path, level, depth);
            let mut end = start + 1;
            while end < n && scope(&graph.nodes[end].path, level, depth) == group {
                end += 1;
            }
            let owner = graph.nodes[start]
                .owner
                .filter(|_| graph.nodes[start].owner_path() == Some(group));
            let from = start as f64 * step;
            let to = end as f64 * step;
            band(s, graph, group, owner, radius, (from, to), level);
            start = end;
        }
    }
    labels
}

/// Keep the Rust keyword legible even on an isolated type with no spokes.
pub(super) fn caption(group: &Group, graph: &Graph<'_>, count: String) -> String {
    if group.kind != "type" {
        return count;
    }
    let kind = graph
        .type_declaration(&group.scope)
        .map_or("impl", |ty| ty.kind);
    if group.functions == 0 {
        kind.to_owned()
    } else {
        format!("{kind} · {count}")
    }
}

// Give every module the same title band. It stays outside the spokes
// and their type labels, even when a miniature opens into a full chart.
pub(super) fn module_heading(
    s: &mut Svg,
    title: &str,
    graph: &Graph<'_>,
    group: &Group,
) -> &'static str {
    let color = scope_color(&group.scope);
    s.group("bezel", |s| {
        if group.shows_children {
            bezel(s, 72);
        } else {
            function_rim(s, graph, group.slots());
        }
        s.ring(450., color, 2.5);
        s.ring(446., SILVER, 0.8);
        s.ring(MODULE_RIM, SILVER, 0.85);
        s.letter(
            &caption(group, graph, super::summary(graph)),
            -TITLE_RADIUS,
            950.,
            40.,
            SILVER,
        );
        for a in [-90., 90.] {
            star(s, polar(TITLE_RADIUS, a), 13., GOLD);
            for b in [-8., 8.] {
                star(s, polar(TITLE_RADIUS, a + b), 4.5, SILVER);
            }
        }
    });
    s.inscription(title, TITLE_RADIUS, 56., color, |s| {
        glyph::sigil(s, &group.name, color)
    });
    color
}

// The next level of the module tree occupies a continuous arc. The
// functions below it occupy individual spokes, including uncalled ones.
fn module_bands(s: &mut Svg, group: &Group, graph: &Graph<'_>, step: f64) -> f64 {
    let mut outer = MODULE_RIM - 4.;
    if group.sectors.first().is_some_and(|a| a.kind != "member") {
        let mut from = 0.;
        let mut used = BTreeSet::new();
        for i in layout::arc_order(group) {
            let arc = &group.sectors[i];
            let to = from + step * arc.nodes.len() as f64;
            if matches!(arc.kind, "free" | "type") {
                from = to;
                continue;
            }
            let width = (outer - 18.) * (to - from).to_radians() * 0.85;
            let prefix = compact(&arc.name, width / 5., i, &mut used);
            s.subject(&arc.path, arc.kind, 0., |s| {
                ring_name(
                    s,
                    (&arc.name, &prefix),
                    (from, to),
                    outer,
                    if arc.kind == "group" {
                        scope_color(&group.scope)
                    } else {
                        scope_color(&arc.path)
                    },
                    true,
                    None,
                );
            });
            from = to;
        }
        outer -= 46.;
    }
    if group.kind != "type"
        && (graph.nodes.iter().any(|n| n.owner.is_some()) || !group.declarations.is_empty())
    {
        let mut from = 0.;
        for methods in graph
            .nodes
            .chunk_by(|a, b| a.owner_path() == b.owner_path())
        {
            let to = from + step * methods.len() as f64;
            if let Some(path) = methods[0].owner_path() {
                type_band(
                    s,
                    graph,
                    path,
                    path.rsplit("::").next().unwrap(),
                    outer,
                    from,
                    to,
                );
            }
            from = to;
        }
        declarations(s, group, graph, from, step);
        outer -= 46.;
    }
    outer
}

fn type_band(
    s: &mut Svg,
    graph: &Graph<'_>,
    path: &str,
    label: &str,
    edge: f64,
    from: f64,
    to: f64,
) {
    s.subject(path, "owner", 0., |s| {
        ring_name(
            s,
            (label, label),
            (from, to),
            edge,
            scope_color(path),
            false,
            graph.type_declaration(path),
        );
    });
}

// No child band spans these empty slots. Use the full width at the rim.
fn declarations(s: &mut Svg, group: &Group, graph: &Graph<'_>, mut from: f64, step: f64) {
    for path in &group.declarations {
        let relative = path
            .strip_prefix(&group.scope)
            .unwrap_or(path)
            .trim_start_matches("::");
        s.group("vacant", |s| {
            type_band(s, graph, path, relative, MODULE_RIM - 4., from, from + step)
        });
        from += step;
    }
}

// Compact bands use a second arc for traits. The gold mark still means pub.
fn band_edge(
    s: &mut Svg,
    ty: Option<&TypeInfo>,
    r: f64,
    (from, to): (f64, f64),
    color: &str,
    pen: f64,
) {
    if ty.is_some_and(|ty| ty.kind == "trait") {
        for edge in [r - 1.9, r + 1.9] {
            s.arc(edge, from, to, color, pen.min(1.8));
        }
    } else {
        s.arc(r, from, to, color, pen);
    }
    if ty.is_some_and(TypeInfo::declared_pub) {
        let size = (r * (to - from).to_radians() * 0.3).min(6.);
        s.group("public-type", |s| {
            s.at(O, (from + to) / 2., 1., |s| {
                diamond(s, Point(0., -r), size, size.min(4.5), GOLD);
            });
        });
    }
}

fn ring_name(
    s: &mut Svg,
    (name, short): (&str, &str),
    (from, to): (f64, f64),
    edge: f64,
    color: &str,
    child: bool,
    ty: Option<&TypeInfo>,
) {
    let mid = (from + to) * 0.5;
    let gap = ((to - from) * 0.065).min(0.85);
    let centre = edge - 22.;
    let reverse = mid.to_radians().cos() < 0.;
    let r = if reverse { -centre } else { centre };
    let width = centre * (to - from - 2. * gap).to_radians() * 0.95;
    // Round line caps use half the pen width on each side of a gap.
    let pen = (1.5 * edge * gap.to_radians()).min(3.6);
    band_edge(s, ty, edge, (from + gap, to - gap), color, pen);
    s.at(O, if reverse { mid + 180. } else { mid }, 1., |s| {
        if child {
            s.arc_label(name, short, r, width, 38.);
        } else {
            s.type_label(name, r, width, color);
        }
    });
    s.sector(
        edge - 44.,
        edge + if child { 1. } else { 4.5 },
        from + gap / 2.,
        to - gap / 2.,
    );
}

fn compact(name: &str, width: f64, index: usize, used: &mut BTreeSet<String>) -> String {
    // Keep a whole word if it fits at a slightly tighter spacing.
    // Prefixes get larger letters and stay below the engraving limit.
    let max = ((width / 4.7) as usize).clamp(1, INSCRIPTION_LIMIT - 1);
    if name.contains(" · ") {
        return (index + 1).to_string();
    }
    let length = name.chars().count();
    if length <= INSCRIPTION_LIMIT && length as f64 * 2.6 <= width && used.insert(name.to_owned()) {
        return name.to_owned();
    }
    let initials: String = name
        .split(['_', ':'])
        .filter_map(|part| part.chars().next())
        .collect();
    if (2..=max + 1).contains(&initials.chars().count()) && used.insert(initials.clone()) {
        return initials;
    }
    for n in [max, max + 1] {
        let prefix: String = name.chars().take(n).collect();
        if used.insert(prefix.clone()) {
            return prefix;
        }
    }
    // Give repeated prefixes a key like a1, a2, b1. Keep the
    // initial as a hint even when a whole family has the same prefix.
    let initial = name.chars().next().unwrap_or('·');
    (1..)
        .map(|n| format!("{initial}{n}"))
        .find(|label| used.insert(label.clone()))
        .unwrap()
}

fn meridian(s: &mut Svg, ports: f64, labels: f64, step: f64) {
    let r = (ports + labels) / 2.;
    let span = step - 2. * (66. / r).asin().to_degrees();
    if span > 2. {
        s.arc(r, -span / 2., span / 2., DIM, 0.7);
    }
    if span > 22. {
        arch(s, ports, r, span);
    }
    star(s, polar(r, 0.), 10., GOLD);
    s.path(
        format_args!(
            "M{}L{}L{}L{}Z",
            polar(ports + 7., 0.),
            polar(r, 1.6),
            polar(labels - 7., 0.),
            polar(r, -1.6)
        ),
        SILVER,
        0.65,
    );
    s.line(polar(ports + 14., 0.), polar(labels - 15., 0.), DIM, 0.65);
    diamond(s, polar(r + 36., 0.), 2.6, 11., GOLD);
}

fn scope(path: &str, level: usize, depth: usize) -> &str {
    let mut separators = path.match_indices("::").map(|(i, _)| i);
    let Some(i) = separators.nth(level) else {
        return "";
    };
    // When deeply nested, keep the full remaining path in the innermost band.
    let end = if level + 1 == depth {
        separators.last().unwrap_or(i)
    } else {
        i
    };
    &path[..end]
}

fn band(
    s: &mut Svg,
    graph: &Graph<'_>,
    group: &str,
    owner: Option<&Item>,
    r: f64,
    (from, to): (f64, f64),
    level: usize,
) {
    let gap = (0.1 * (to - from)).min(0.6);
    let mid = (from + to) / 2.;
    let centre = r - BAND / 2.;
    let color = scope_color(group);
    let (group, kind) = if group.is_empty() {
        let Some(file) = graph.root_file("").filter(|_| level == 0) else {
            s.arc(centre, from + gap, to - gap, DIM, 0.6);
            star(s, polar(centre, mid), 6., GOLD);
            return;
        };
        (file, "file")
    } else {
        (group, "scope")
    };
    s.subject(group, kind, 0., |s| {
        if let Some(ty) = owner.and_then(|item| item.ty.as_ref()) {
            s.description(format_args!("{} {group}", ty.kind));
        }
        band_edge(
            s,
            graph.type_declaration(group),
            r,
            (from + gap, to - gap),
            color,
            1.6,
        );
        s.arc(r - BAND + 2., from + gap, to - gap, DIM, 0.55);
        s.at(O, from, 1., |s| {
            diamond(
                s,
                polar(centre, 0.),
                2f64.min(centre * gap.to_radians()),
                11.,
                GOLD,
            )
        });
        let width = centre * (to - from - 2. * gap).to_radians() * 0.95;
        // Drop only the ancestors already named on the enclosing bands.
        // The innermost band can include several levels of a deep path.
        let mut text = group;
        for _ in 0..level {
            text = text.split_once("::").unwrap().1;
        }
        let reverse = mid.to_radians().cos() < 0.;
        let angle = if reverse { mid + 180. } else { mid };
        let radius = if reverse { -centre } else { centre };
        let mut advance = 0.;
        s.at(O, angle, 1., |s| {
            advance = s.identifier(text, radius, width, 23., color);
        });
        let clearance = ((advance / 2. + 14.) / centre).to_degrees();
        if (to - from) / 2. > clearance + 5. {
            for dir in [-1., 1.] {
                s.at(O, mid, 1., |s| {
                    s.reflect(dir, 1., |s| {
                        let stop = (to - from) / 2. - 1.5;
                        s.arc(centre, clearance + 1.5, stop, DIM, 0.6);
                        star(s, polar(centre, clearance), 6., GOLD);
                        s.dot(polar(centre, stop), 1.6, color);
                    })
                });
            }
        }
        s.sector(r - BAND, r, from + gap / 2., to - gap / 2.);
    });
}

pub(super) fn bezel(s: &mut Svg, n: usize) {
    // A circle of child modules has no function slots.
    // Keep the dotted border and reserve the divisions for declarations.
    s.ring(453., SILVER, 0.8);
    s.ring(465., GOLD, 1.25);
    let ticks = n * 72usize.div_ceil(n);
    let pen = (440. / ticks as f64).min(1.);
    s.repeat(ticks, 0., |s| {
        s.dot(polar(459., 180. / ticks as f64), pen, SILVER);
    });
    compass(s);
}

// Each public function keeps its own section of the graduated rim.
// The call ports farther out are independent of the declaration.
fn function_rim(s: &mut Svg, graph: &Graph<'_>, n: usize) {
    if n == 0 {
        return compass(s);
    }
    let step = 360. / n as f64;
    let gap = (step * 0.095).min(0.52);
    let ticks = 72usize.div_ceil(n);
    let pitch = (step - 2. * gap) / ticks as f64;
    let pen = (440. / (n * ticks) as f64).min(1.);
    let angles = graph
        .nodes
        .iter()
        .enumerate()
        .filter_map(|(i, node)| node.item.declared_pub().then_some(i as f64 * step));
    s.repeat_at(angles, |s| {
        s.group("public", |s| {
            s.arc(453., gap, step - gap, SILVER, 0.85 * pen);
            s.arc(465., gap, step - gap, GOLD, 1.65 * pen);
            for i in 0..=ticks {
                let a = gap + pitch * i as f64;
                s.line(polar(454., a), polar(465., a), GOLD, 0.9 * pen);
                if i < ticks {
                    s.dot(polar(459., a + pitch / 2.), pen, SILVER);
                }
            }
        });
    });
    compass(s);
}

fn compass(s: &mut Svg) {
    s.ring(469., DIM, 0.7);
    s.repeat(8, 0., |s| {
        diamond(s, polar(461., 0.), 3., 15., GOLD);
    });
}

fn centre(
    s: &mut Svg,
    label: &str,
    r: f64,
    c: &str,
    summary: Option<&str>,
    inks: &[&str],
    graph: &Graph<'_>,
) {
    let core = r * if summary.is_some() { 0.58 } else { 0.91 };
    s.ring(r, c, 2.3);
    s.ring(r - 3., SILVER, 0.7);
    s.ring(core + 2., SILVER, 0.95);
    if let Some(summary) = summary {
        let title = (r + core) / 2.;
        s.heading(label, title, title * 147_f64.to_radians(), r * 0.36, c);
        s.letter(summary, -title, title * 2.6, r * 0.26, SILVER);
        for a in [90., 270.] {
            star(s, polar(title, a), r * 0.06, GOLD);
        }
    }
    s.at(O, 0., core / 100., |s| {
        weave::draw(s, c, inks, graph);
        s.at(O, 0., 2.88, |s| {
            s.group("sigil", |s| glyph::sigil(s, label, c))
        });
    });
}

fn spoke(
    s: &mut Svg,
    item: &Item,
    (r, end): (f64, f64),
    angle: f64,
    step: f64,
    lettering: f64,
    color: &str,
) -> f64 {
    let chord = r * step.to_radians();
    let size = (chord * 0.4).min(((end - r) * 0.19).min(28.));
    let pen = (chord / 14.).min(1.);
    let token = r + size + 7. * pen;
    if !item.is_function() {
        // Its child band already names this module. Reserve the angle
        // without giving a module with no functions a function label.
        star(s, polar(token, angle), size, DIM);
        return token;
    }
    let start = token + size + 3. * pen;
    let rotation = if angle > 180. {
        angle + 90.
    } else {
        angle - 90.
    };
    let mid = (start + end) / 2.;
    let mut label = (0., 0.);
    s.spoke(|s| {
        glyph::badge(s, polar(token, angle), size, &item.name, color);
        s.at(polar(mid, angle), rotation, 1., |s| {
            label = s.spoke_label(&item.name, end - start - 5., chord * 0.96, lettering, color);
        });
        if step < 22.5 {
            let boundary = angle - step / 2.;
            s.line(
                polar(start, boundary),
                polar(end - 5., boundary),
                DIM,
                0.48 * pen,
            );
            s.dot(polar(r + 4. * pen, boundary), 1.1 * pen, GOLD);
        }
    });
    // When the name is too small to read, a stroke occupies its exact
    // position and extent. Its colour matches the function's sigil.
    let (em, width) = label;
    s.wave(
        polar(mid - width / 2., angle),
        polar(mid + width / 2., angle),
        color,
        (chord * 0.45).min(4.5),
        em,
        size * 2.,
    );
    let half = (step / 2.).min(19.);
    s.sector(r - 4., end, angle - half, angle + half);
    mid + width / 2.
}

/// Recursion returns to the same function.
fn loopback(s: &mut Svg, r: f64, (start, end): (f64, f64), color: &str, width: f64) {
    let a = polar(r, start);
    let b = polar(r, end);
    let p = polar(r - 46., start + 6.);
    let q = polar(r - 46., end - 6.);
    s.path(format_args!("M{a}C{p} {q} {b}"), color, width);
}

/// As the angular distance increases, let the call dip towards the
/// centre while keeping the title and its counts clear.
fn link(s: &mut Svg, (r, hub): (f64, f64), (start, end): (f64, f64), color: &str, width: f64) {
    let angle = curve::turn(start, end);
    let reach = (angle.abs() / 180.).powf(1.25);
    let middle = (r - 31.) * (1. - reach) + (hub + 14.) * reach;
    s.path(curve::bend(r, start, end, middle), color, width);
}

fn arch(s: &mut Svg, inner: f64, r: f64, span: f64) {
    // A pair of fine arches and a dotted meridian in each broad opening.
    let half = (span / 2. - 2.).min(55.);
    let gap = r - inner;
    for direction in [-1., 1.] {
        s.reflect(direction, 1., |s| {
            let joint = polar(inner + 3., half);
            let peak = polar(r + 14., 0.);
            for offset in [0., 7.] {
                let ctrl = polar(r + offset, half * 0.88);
                s.path(format_args!("M{joint}Q{ctrl} {peak}"), DIM, 0.6);
            }
            let middle = polar(inner + gap * 0.39, half * 0.63);
            star(s, middle, 7., SILVER);
            if half < 9. {
                return;
            }
            s.dot(polar(r, half + 1.), 2.5, GOLD);
            s.arc(r - 12., 6., half, SILVER, 0.7);
            s.arc(r + 18., 5., half, GOLD, 0.6);
            let count = (half / 1.8) as usize;
            for i in 0..count {
                let angle = 5. + (half - 5.) * i as f64 / count as f64;
                let length = if i % 5 == 0 { 9. } else { 4. };
                s.line(
                    polar(r + 8., angle),
                    polar(r + 8. + length, angle),
                    GOLD,
                    0.65,
                );
            }
        });
    }
}
