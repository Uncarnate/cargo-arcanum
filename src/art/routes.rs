//! Route individual calls around the other circles on the map.
//! A shared visibility graph gives nearby calls a similar direction.
//! The final curves run continuously between the two functions' ports.
use std::{cmp::Reverse, collections::BinaryHeap, fmt::Write};

use super::{
    curve,
    layout::{Disk, spacing},
};
use crate::{
    source::Edge,
    svg::{Point, polar},
};

/// Fraction occupied by the chart. The remaining annulus is reserved
/// for curves that need to turn around their own circle.
pub(super) const INNER: f64 = 0.86;

const PORTS: usize = 16;
const CLEARANCE: f64 = 2.5;
const THREAD_GAP: f64 = 1.25;

impl Point {
    fn distance(self, other: Point) -> f64 {
        (self.0 - other.0).hypot(self.1 - other.1)
    }

    fn towards(self, other: Point, t: f64) -> Point {
        Point(
            self.0 + (other.0 - self.0) * t,
            self.1 + (other.1 - self.1) * t,
        )
    }
}

fn visible<'a>(disks: impl IntoIterator<Item = &'a Disk>, a: Point, b: Point, margin: f64) -> bool {
    let (x, y) = (b.0 - a.0, b.1 - a.1);
    let norm = (x * x + y * y).max(1e-12);
    disks.into_iter().all(|d| {
        let (u, v) = (d.p.0 - a.0, d.p.1 - a.1);
        let t = ((x * u + y * v) / norm).clamp(0., 1.);
        (u - t * x).powi(2) + (v - t * y).powi(2) >= (d.r + margin).powi(2)
    })
}

// The deviation of a quadratic from its chord is at most half the
// control point's distance to the chord midpoint. Each split quarters it.
fn clear_curve(disks: &[Disk], a: Point, control: Point, b: Point) -> bool {
    let middle = a.towards(b, 0.5);
    let error = 0.5 * middle.distance(control);
    if visible(disks, a, b, THREAD_GAP * spacing(disks.len()) + error) {
        return true;
    }
    if error < 0.2 {
        return false;
    }
    let mid = middle.towards(control, 0.5);
    clear_curve(disks, a, a.towards(control, 0.5), mid)
        && clear_curve(disks, mid, control.towards(b, 0.5), b)
}

/// A segment can carry several lanes. Keep its cost in hundredths of a
/// drawing unit so ties in the shortest path search are deterministic.
struct Segment {
    ends: [usize; 2],
    length: u64,
    traffic: u64,
    penalty: u64,
}

impl Segment {
    fn cost(&self, traffic: bool) -> u64 {
        // A small charge per corner avoids unnecessarily jagged routes.
        let rate = match self.traffic {
            0 => 100,
            n => 42 + 13 * n.saturating_sub(8),
        };
        420 + if traffic {
            self.length * rate / 100 + self.penalty
        } else {
            self.length
        }
    }
}

struct Network {
    points: Vec<Point>,
    segments: Vec<Segment>,
    neighbours: Vec<Vec<(usize, usize)>>,
}

fn crosses(a: Point, b: Point, p: Point, q: Point) -> bool {
    let side = |a: Point, b: Point, p: Point| (b.0 - a.0) * (p.1 - a.1) - (p.0 - a.0) * (b.1 - a.1);
    side(a, b, p) * side(a, b, q) < 0. && side(p, q, a) * side(p, q, b) < 0.
}

impl Network {
    fn new(disks: &[Disk], margin: f64) -> Self {
        let unit = spacing(disks.len());
        let mut points = Vec::new();
        for &d in disks {
            for i in 0..PORTS {
                points.push(position(d, margin, 360. * i as f64 / PORTS as f64));
            }
        }
        let mut segments = Vec::new();
        let mut neighbours = vec![Vec::new(); points.len()];
        for (i, &p) in points.iter().enumerate() {
            for (j, &q) in points[..i].iter().enumerate() {
                // Consecutive ports need to see one another even on a
                // large circle, where the chord cuts further into the rim.
                let adjacent = i / PORTS == j / PORTS && (i - j == 1 || i - j == PORTS - 1);
                let room = if adjacent {
                    (CLEARANCE + 0.1) * unit
                } else {
                    margin * 0.76
                };
                // Most port pairs face the wrong way. Test their own rims
                // before scanning the rest of a large map for obstacles.
                let ends = [&disks[i / PORTS], &disks[j / PORTS]];
                if visible(ends.into_iter().chain(disks), p, q, room) {
                    let id = segments.len();
                    neighbours[i].push((j, id));
                    neighbours[j].push((i, id));
                    segments.push(Segment {
                        ends: [i, j],
                        length: (p.distance(q) * 100.).round() as u64,
                        traffic: 0,
                        penalty: 0,
                    });
                }
            }
        }
        Self {
            points,
            segments,
            neighbours,
        }
    }

    // Prefer joining an existing route to crossing it. A junction has a
    // smaller cost than a crossing. Reusing the same stretch earns a discount
    // until the lanes would get too close together.
    fn reserve(&mut self, route: &[usize]) {
        for segment in &mut self.segments {
            let [i, j] = segment.ends;
            for pair in route.windows(2) {
                match (pair.contains(&i), pair.contains(&j)) {
                    (true, true) => segment.traffic += 1,
                    (true, false) | (false, true) => segment.penalty += 880,
                    _ => {
                        if crosses(
                            self.points[i],
                            self.points[j],
                            self.points[pair[0]],
                            self.points[pair[1]],
                        ) {
                            segment.penalty += 7100;
                        }
                    }
                }
            }
        }
    }

    fn path(&self, from: usize, to: usize, traffic: bool) -> Vec<usize> {
        let starts = from * PORTS..(from + 1) * PORTS;
        self.search(starts.map(|i| (i, 0)), to, traffic)
    }

    fn search(
        &self,
        starts: impl Iterator<Item = (usize, u64)>,
        to: usize,
        traffic: bool,
    ) -> Vec<usize> {
        let mut costs = vec![u64::MAX; self.points.len()];
        let mut prior = vec![None; self.points.len()];
        let mut queue = BinaryHeap::new();
        for (i, cost) in starts {
            costs[i] = cost;
            queue.push(Reverse((cost, i)));
        }
        while let Some(Reverse((cost, i))) = queue.pop() {
            if cost > costs[i] {
                continue;
            }
            if i / PORTS == to {
                let mut path = Vec::new();
                let mut port = Some(i);
                while let Some(j) = port {
                    path.push(j);
                    port = prior[j];
                }
                path.reverse();
                return path;
            }
            for &(j, id) in &self.neighbours[i] {
                let next = cost + self.segments[id].cost(traffic);
                if next < costs[j] {
                    costs[j] = next;
                    prior[j] = Some(i);
                    queue.push(Reverse((next, j)));
                }
            }
        }
        unreachable!("disjoint disks have connected outer rims")
    }

    fn route(&mut self, from: usize, to: usize) -> Vec<usize> {
        let length = |path: &[usize]| -> f64 {
            path.windows(2)
                .map(|p| self.points[p[0]].distance(self.points[p[1]]))
                .sum()
        };
        let mut path = self.path(from, to, true);
        // Avoid a lap around the entire drawing to miss a single crossing.
        let shortest = self.path(from, to, false);
        if length(&path) > 2. * length(&shortest) + 40. {
            path = shortest;
        }
        self.reserve(&path);
        path
    }
}

fn position(disk: Disk, margin: f64, angle: f64) -> Point {
    let p = polar(disk.r + margin, angle);
    Point(p.0 + disk.p.0, p.1 + disk.p.1)
}

// Sort passing calls by the side from which they approach and leave
// each port, then spread them across the available clearance.
fn separate_lanes(disks: &[Disk], routes: &[Vec<usize>], paths: &mut [Vec<Point>], margin: f64) {
    let mut lanes = vec![Vec::new(); disks.len() * PORTS];
    for (i, path) in paths.iter().enumerate() {
        let last = path.len() - 1;
        for j in 1..last {
            let p = path[j];
            let slot = routes[i][j];
            let center = disks[slot / PORTS].p;
            let side = |q: Point| {
                ((p.0 - center.0) * (q.0 - p.0) + (p.1 - center.1) * (q.1 - p.1)) / p.distance(q)
            };
            lanes[slot].push((side(path[0]) + side(path[last]), i, j));
        }
    }
    for (slot, through) in lanes.iter_mut().enumerate() {
        if through.len() < 2 {
            continue;
        }
        through.sort_by(|a, b| a.0.total_cmp(&b.0));
        let count = through.len() as f64;
        let unit = spacing(disks.len());
        let step = (2.1 * unit).min((margin - 5. * unit) * 2. / count);
        let angle = (slot % PORTS) as f64 * 360. / PORTS as f64;
        for (k, &(_, i, j)) in through.iter().enumerate() {
            let shift = (k as f64 - (count - 1.) / 2.) * step;
            paths[i][j] = position(disks[slot / PORTS], margin + shift, angle);
        }
    }
}

// Keep the approaches in the order they reach the disk. Put direct
// return calls on the opposite side of the same bearing.
fn space_endpoints(disks: &[Disk], links: &[Edge], paths: &mut [Vec<Point>]) {
    let unit = spacing(disks.len());
    let mut terminals = vec![Vec::new(); disks.len()];
    for (i, path) in paths.iter().enumerate() {
        let last = path.len() - 1;
        let edge = &links[i];
        for (id, j, near, dir) in [
            (edge.from, 0, path[1], -1.),
            (edge.to, last, path[last - 1], 1.),
        ] {
            let center = disks[id].p;
            let angle = (near.0 - center.0).atan2(center.1 - near.1).to_degrees();
            terminals[id].push((if last == 1 { angle + dir } else { angle }, i, j));
        }
    }
    for (&d, ends) in disks.iter().zip(terminals.iter_mut()) {
        if ends.is_empty() {
            continue;
        }

        ends.sort_by(|a, b| a.0.total_cmp(&b.0));
        let sep = (8. * unit / (d.r + 5. * unit))
            .to_degrees()
            .min(352. / ends.len() as f64);
        // Share the displacement between each pair, including the pair
        // straddling the angle wrap. Stop when no two ends are too close.
        for _ in 0..80 {
            let mut settled = true;
            for k in 0..ends.len() {
                let n = (k + 1) % ends.len();
                let diff = ends[n].0 - ends[k].0 + if n == 0 { 360. } else { 0. };
                if diff + 0.001 < sep {
                    settled = false;
                    let delta = (sep - diff) * 0.5;
                    ends[k].0 -= delta;
                    ends[n].0 += delta;
                }
            }
            if settled {
                break;
            }
        }
        for &(angle, i, j) in ends.iter() {
            paths[i][j] = position(d, 5. * unit, angle);
        }
    }
}

/// Spacing adjacent lanes can introduce a hairpin. Skip a waypoint if
/// the shortcut removes a sharp turn and still clears every circle.
fn straighten(path: &mut Vec<Point>, disks: &[Disk]) {
    let mut i = 1;
    while i + 1 < path.len() {
        let (a, p, b) = (path[i - 1], path[i], path[i + 1]);
        if a.distance(b) < 0.92 * (a.distance(p) + p.distance(b))
            && visible(disks, a, b, CLEARANCE * spacing(disks.len()))
        {
            path.remove(i);
            i = (i - 1).max(1);
        } else {
            i += 1;
        }
    }
}

pub(super) struct Routes<'a> {
    disks: &'a [Disk],
    links: &'a [Edge],
    paths: Vec<Vec<Point>>,
}

impl<'a> Routes<'a> {
    pub fn new(disks: &'a [Disk], links: &'a [Edge]) -> Self {
        if links.is_empty() {
            return Self {
                disks,
                links,
                paths: Vec::new(),
            };
        }
        // Reserve roughly two fifths of the narrowest passage on each
        // side. Keep the remaining space available for lane changes.
        let mut gap: f64 = 40.;
        for (i, d) in disks.iter().enumerate() {
            for other in &disks[..i] {
                gap = gap.min(d.p.distance(other.p) - d.r - other.r);
            }
        }
        let unit = spacing(disks.len());
        let clearance = CLEARANCE * unit;
        let margin = (gap * 0.41).max(8. * unit);
        let mut network = Network::new(disks, margin);
        let mut order: Vec<_> = (0..links.len()).collect();
        order.sort_by_key(|&i| {
            let e = &links[i];
            let (a, b) = (disks[e.from], disks[e.to]);
            (a.p.distance(b.p) - a.r - b.r) as i32
        });
        let mut routes = vec![Vec::new(); links.len()];
        for i in order {
            let edge = &links[i];
            routes[i] = network.route(edge.from, edge.to);
        }

        let mut paths: Vec<Vec<_>> = routes
            .iter()
            .map(|route| route.iter().map(|&port| network.points[port]).collect())
            .collect();

        separate_lanes(disks, &routes, &mut paths, margin);
        space_endpoints(disks, links, &mut paths);

        // A shifted lane can graze a disk. Try keeping its endpoint and
        // turning at the original port. If two waypoints still have no
        // line of sight, move just that pair towards the known clear route.
        for (path, route) in paths.iter_mut().zip(&mut routes) {
            let n = path.len() - 1;
            for (end, near, at) in [(n, n - 1, n), (0, 1, 1)] {
                let slot = route[end];
                let p = network.points[slot];
                if !visible(disks, path[end], path[near], clearance)
                    && visible(disks, path[end], p, clearance)
                {
                    path.insert(at, p);
                    route.insert(at, slot);
                }
            }
            while let Some(j) = path
                .windows(2)
                .position(|p| !visible(disks, p[0], p[1], clearance))
            {
                for k in j..=j + 1 {
                    path[k] = path[k].towards(network.points[route[k]], 0.5);
                }
            }
            straighten(path, disks);
        }
        Self {
            disks,
            links,
            paths,
        }
    }

    /// Spread calls across a clear passage. Keep the order of the source
    /// functions, breaking ties by the order on the facing side of the target.
    pub fn order(&self, i: usize, (from, to): (f64, f64)) -> (f64, f64) {
        let path = &self.paths[i];
        let link = &self.links[i];
        (
            curve::turn(angle(self.disks[link.from], path[0]), from),
            curve::turn(to, angle(self.disks[link.to], path[path.len() - 1])),
        )
    }

    /// Choose a perpendicular offset for each waypoint. Space the pairs
    /// evenly between the two edges of the available passage.
    pub fn spread(&self, i: usize, count: usize) -> Spread {
        let path = &self.paths[i];
        let link = &self.links[i];
        let (a, b) = (self.disks[link.from], self.disks[link.to]);
        // Keep busy ribbons from fanning across the whole smaller ring.
        let size = ((count as f64).log2() * 0.12).min(0.30) * a.r.min(b.r);
        let mut width = vec![size; path.len()];
        let last = path.len() - 1;
        let axis: Vec<_> = (0..=last)
            .map(|j| {
                let (start, end) = if j == 0 {
                    (a.p, path[0])
                } else if j == last {
                    (path[last], b.p)
                } else {
                    (path[j - 1], path[j + 1])
                };
                let norm = start.distance(end).max(0.001);
                Point((start.1 - end.1) / norm, (end.0 - start.0) / norm)
            })
            .collect();

        // Make room on both sides of the route. A bottleneck should
        // narrow the strands only where the space actually runs out.
        let shifted =
            |j: usize, x: f64| Point(path[j].0 + x * axis[j].0, path[j].1 + x * axis[j].1);
        for j in 0..last {
            for sign in [-1., 1.] {
                while !visible(
                    self.disks,
                    shifted(j, sign * width[j]),
                    shifted(j + 1, sign * width[j + 1]),
                    THREAD_GAP * spacing(self.disks.len()),
                ) {
                    width[j] *= 0.82;
                    width[j + 1] *= 0.82;
                }
            }
        }
        Spread(
            axis.into_iter()
                .zip(width)
                .map(|(p, w)| Point(p.0 * w, p.1 * w))
                .collect(),
        )
    }

    // Even with clear outer edges, the space between them can contain
    // an obstacle. Fall back towards the known clear centre of the path.
    fn offset_route(&self, i: usize, spread: &Spread, mut shift: f64) -> Vec<Point> {
        let mut route = self.paths[i].clone();
        loop {
            for ((p, center), offset) in route.iter_mut().zip(&self.paths[i]).zip(&spread.0) {
                *p = Point(center.0 + shift * offset.0, center.1 + shift * offset.1);
            }
            if route.windows(2).all(|p| {
                visible(
                    self.disks,
                    p[0],
                    p[1],
                    THREAD_GAP * spacing(self.disks.len()),
                )
            }) {
                return route;
            }
            shift *= 0.9;
        }
    }

    pub fn strand(&self, i: usize, spread: &Spread, t: f64, (from, to): (Port, Port)) -> Strand {
        let link = &self.links[i];
        let (a, b) = (self.disks[link.from], self.disks[link.to]);
        let route = self.offset_route(i, spread, t);
        let start = rim(a, from, route[0]);
        let end = rim(b, to, *route.last().unwrap());
        let first = start.len();
        let last = first + route.len() - 1;
        let mut points = Vec::with_capacity(start.len() + route.len() + end.len());
        points.extend(start);
        points.extend_from_slice(&route);
        points.extend(end.rev());

        smooth(self.disks, &points, first, last)
    }
}

/// The endpoints on a parent rim also anchor the faint paths to its children.
pub(super) struct Strand {
    pub path: String,
    pub start: Point,
    pub end: Point,
}

pub(super) struct Lead {
    pub pair: (usize, usize),
    pub color: &'static str,
    pub incoming: bool,
    pub angle: f64,
}

fn smooth(disks: &[Disk], points: &[Point], first: usize, last: usize) -> Strand {
    // Meet halfway between successive control points, sharing a
    // tangent at every join. Tighten turns around intervening disks
    // only when the full quadratic would cut a corner.
    let mut path = format!("M{}", points[0]);
    let mut previous = 0.;
    for j in 1..points.len() - 1 {
        let (a, p, b) = (points[j - 1], points[j], points[j + 1]);
        let mut f = 0.5;
        if first < j && j < last {
            while f > 0.001 && !clear_curve(disks, p.towards(a, f), p, p.towards(b, f)) {
                f *= 0.5;
            }
        }
        if previous + f < 1. {
            write!(path, "L{}", p.towards(a, f)).unwrap();
        }
        write!(path, "Q{p} {}", p.towards(b, f)).unwrap();
        previous = f;
    }
    write!(path, "L{}", points.last().unwrap()).unwrap();
    Strand {
        start: points[0],
        end: *points.last().unwrap(),
        path,
    }
}

/// A path from the containing circle to one of its children.
/// Use the same visibility graph and the same final turn as a local call.
pub(super) struct Boundary<'a> {
    disks: &'a [Disk],
    network: Network,
}

impl<'a> Boundary<'a> {
    pub fn new(disks: &'a [Disk]) -> Self {
        Self {
            disks,
            network: Network::new(disks, 8. * spacing(disks.len())),
        }
    }

    pub fn strand(
        &self,
        disk: usize,
        port: Port,
        edge: Point,
        approach: Point,
        incoming: bool,
    ) -> Strand {
        let unit = spacing(self.disks.len());
        let starts = self
            .network
            .points
            .iter()
            .enumerate()
            .filter(|&(_, &p)| visible(self.disks, approach, p, CLEARANCE * unit))
            .map(|(i, &p)| (i, (p.distance(approach) * 100.).round() as u64));
        let route = self.network.search(starts, disk, false);
        let mut points = vec![edge, approach];
        for slot in route {
            let d = self.disks[slot / PORTS];
            let angle = (slot % PORTS) as f64 * 360. / PORTS as f64;
            points.push(position(d, 8. * unit, angle));
        }
        let last = points.len() - 1;
        points.extend(rim(self.disks[disk], port, points[last]).rev());
        if incoming {
            smooth(self.disks, &points, 0, last)
        } else {
            points.reverse();
            smooth(
                self.disks,
                &points,
                points.len() - 1 - last,
                points.len() - 1,
            )
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Port {
    Rim,
    Spoke(f64),
    Free { incoming: bool },
}

// The side facing the call keeps the name above and the loop below clear.
// Turn around the outside of the name when the call comes from above.
fn free_port(d: Disk, exit: f64, incoming: bool, points: &mut [Point; 7]) -> usize {
    let badge = d.badge();
    // One dot and one arrow per quadrant, even for many callers.
    let mid = if exit.abs() < 90. { 86. } else { 116. };
    let side = exit.signum() * mid + if incoming { -7.5 } else { 7.5 };
    points[0] = position(badge, 0.16 * badge.r, side);
    points[1] = position(badge, 0.6 * badge.r, side);
    if exit.abs() < 45. {
        points[2] = position(d, 0.17 * d.r, exit.signum() * 45.);
        3
    } else if exit.abs() > 150. {
        points[2] = position(d, 0.1 * d.r, exit.signum() * 155.);
        3
    } else {
        2
    }
}

fn rim(
    d: Disk,
    port: Port,
    exit: Point,
) -> impl DoubleEndedIterator<Item = Point> + ExactSizeIterator {
    let width = d.r * (1. - INNER);
    let exit = angle(d, exit);
    let mut points = [d.p; 7];
    let len = match port {
        Port::Free { incoming } => free_port(d, exit, incoming, &mut points),
        // A child map has no fixed port. Meet the facing edge directly.
        Port::Rim => {
            points[0] = position(d, -width, exit);
            1
        }
        // A spoke can be on the far side. Turn in steps of at most 30°.
        Port::Spoke(origin) => {
            let delta = curve::turn(origin, exit);
            points[0] = position(d, -width, origin);
            for (i, p) in points[1..].iter_mut().enumerate() {
                let t = i as f64 / 6.;
                *p = position(d, -0.6 * width * (1. - t), origin + t * delta);
            }
            7
        }
    };
    points.into_iter().take(len)
}

pub(super) struct Spread(Vec<Point>);

pub(super) fn angle(disk: Disk, point: Point) -> f64 {
    (point.0 - disk.p.0).atan2(disk.p.1 - point.1).to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svg::O;

    #[test]
    fn free_functions_keep_calls_beside_the_badge_and_away_from_the_loop() {
        let disk = Disk { p: O, r: 48. };
        let badge = disk.badge();
        for degrees in [-165., -120., -60., -15., 0., 15., 60., 120., 165., 180.] {
            let exit = position(disk, 20., degrees);
            let ends = [false, true]
                .map(|incoming| rim(disk, Port::Free { incoming }, exit).next().unwrap());
            for end in ends {
                assert!(end.distance(badge.p) > badge.r);
                assert!((end.0 - badge.p.0).abs() > 0.9 * badge.r);
                assert!((end.0 - badge.p.0) * (exit.0 - disk.p.0) >= 0.);
            }
            assert!(ends[0].distance(ends[1]) > 0.2 * badge.r);
        }
    }

    #[test]
    fn child_maps_use_the_facing_edges_without_rim_turns() {
        let disks = [
            Disk { p: O, r: 48. },
            Disk {
                p: Point(160., 0.),
                r: 48.,
            },
        ];
        let links = [Edge {
            from: 0,
            to: 1,
            count: 1,
        }];
        let routes = Routes::new(&disks, &links);
        let line = routes.strand(0, &routes.spread(0, 1), 0., (Port::Rim, Port::Rim));
        // The router leaves a degree of space for a possible return call.
        assert!((angle(disks[0], line.start) - 90.).abs() < 1.01);
        assert!((angle(disks[1], line.end) + 90.).abs() < 1.01);
        assert_eq!(line.path.matches('Q').count(), 2);
    }

    #[test]
    fn adjacent_pairs_have_distinct_crossings_even_with_a_common_callee() {
        let disks = [
            Disk { p: O, r: 48. },
            Disk {
                p: Point(160., 0.),
                r: 36.,
            },
        ];
        let links = [Edge {
            from: 0,
            to: 1,
            count: 320,
        }];
        let routes = Routes::new(&disks, &links);
        let spread = routes.spread(0, 320);
        for offset in &spread.0 {
            assert!(offset.distance(O) <= 0.30 * disks[1].r + 1e-6);
        }
        let mut previous = f64::NEG_INFINITY;
        for i in 0..320 {
            let t = (2. * f64::from(i) + 1.) / 320. - 1.;
            let path = routes.offset_route(0, &spread, t);
            let crossing = path[0].towards(path[1], 0.5);
            assert!(crossing.1 > previous);
            previous = crossing.1;
        }
    }

    #[test]
    fn calls_around_a_large_intervening_circle_have_a_continuous_route() {
        let disks = [
            Disk {
                p: Point(-200., 0.),
                r: 45.,
            },
            Disk { p: O, r: 135. },
            Disk {
                p: Point(200., 0.),
                r: 45.,
            },
        ];
        let links = [
            Edge {
                from: 0,
                to: 2,
                count: 1,
            },
            Edge {
                from: 2,
                to: 0,
                count: 2,
            },
        ];
        let routes = Routes::new(&disks, &links);
        assert!(!clear_curve(
            &disks,
            Point(-149., 0.),
            Point(0., 80.),
            Point(149., 0.)
        ));
        let (forward, backward) = (&routes.paths[0], &routes.paths[1]);
        assert!(forward[0].distance(*backward.last().unwrap()) > 5.);
        assert!(backward[0].distance(*forward.last().unwrap()) > 5.);
        for route in &routes.paths {
            assert!(route.len() > 2);
            for pair in route.windows(2) {
                assert!(visible(&disks, pair[0], pair[1], CLEARANCE));
            }
        }
        for i in 0..links.len() {
            let spread = routes.spread(i, 120);
            for step in -60..=60 {
                let path = routes.offset_route(i, &spread, f64::from(step) / 60.);
                assert!(
                    path.windows(2)
                        .all(|p| visible(&disks, p[0], p[1], THREAD_GAP))
                );
            }
        }
    }
}
