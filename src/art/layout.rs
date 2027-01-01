//! Circle placement in logical page units. Groups are sorted largest first.
//! No random state or platform font metrics.
use std::f64::consts::PI;

use crate::{
    source::{Atlas, Group},
    svg::*,
};

#[derive(Clone, Copy)]
pub(super) struct Disk {
    pub p: Point,
    pub r: f64,
}

impl Disk {
    /// A free function shares its allotted space with its name above
    /// and a possible recursive call below. Route to the sigil itself.
    pub fn badge(self) -> Self {
        Self {
            p: Point(self.p.0, self.p.1 + 0.20 * self.r),
            r: 0.54 * self.r,
        }
    }
}

// Keep the same proportion of open space as the map grows. On a very
// wide page, fixed gutters alone would eventually exceed the paper area.
pub(super) fn spacing(count: usize) -> f64 {
    (12. / (count as f64).sqrt()).min(1.)
}

pub(super) fn constellation(atlas: &Atlas, canvas: Canvas) -> Vec<Disk> {
    let (w, h) = canvas.dimensions();
    // Leave space for calls around the perimeter too.
    let (x, y) = (w / 2. - 56., h / 2. - 135.);
    if atlas.groups.len() == 1 {
        // A lone circle has no external calls. Give the full space between
        // heading and legend to its functions and their labels.
        return vec![Disk {
            p: O,
            r: x.min(y) / super::routes::INNER,
        }];
    }
    let max = atlas.groups[0].functions.max(1) as f64;
    let sizes: Vec<_> = atlas
        .groups
        .iter()
        .map(|g| {
            if g.kind == "free" {
                0.24 + 0.24 / max.sqrt()
            } else {
                0.28 + 0.72 * (g.functions.max(1) as f64 / max).sqrt()
            }
        })
        .collect();
    // Use the same weight for swaps, attraction and the final score.
    // Diminishing returns keep a busy hub from dominating its neighbours.
    let links: Vec<_> = atlas
        .links
        .iter()
        .map(|e| (e.from, e.to, (e.count as f64).ln_1p()))
        .collect();
    // The first angle affects which neighbours end up together when the
    // spiral settles. Prefer short gaps where many threads cross between rims.
    let cost = |disks: &[Disk]| -> f64 {
        links
            .iter()
            .map(|&(from, to, weight)| {
                let (a, b) = (disks[from], disks[to]);
                weight * ((a.p.0 - b.p.0).hypot(a.p.1 - b.p.1) - a.r - b.r)
            })
            .sum()
    };
    // Pull small groups containing free functions or types together so
    // their labels are readable. Larger maps need wider corridors.
    let compact = atlas.expand_modules
        && sizes.len() <= 24
        && atlas
            .groups
            .iter()
            .any(|g| matches!(g.kind, "type" | "free"));
    let trials = if links.len() > sizes.len() { 12 } else { 1 };
    (0..trials)
        .map(|i| {
            let phase = if trials == 1 { 40. } else { 15. * f64::from(i) };
            let disks = place(x, y, &sizes, &links, phase, compact);
            (cost(&disks), disks)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap()
        .1
}

/// Exchange pairs of positions when that shortens the links to their
/// neighbours. The link between the two positions has the same length
/// either way.
fn shorten<T: Copy>(
    points: &mut [T],
    links: impl IntoIterator<Item = (usize, usize, f64)>,
    first: usize,
    distance: impl Fn(T, T) -> f64,
) {
    let mut neighbours = vec![Vec::new(); points.len()];
    for (from, to, weight) in links {
        neighbours[from].push((to, weight));
        neighbours[to].push((from, weight));
    }
    for _ in 0..4 {
        let mut changed = false;
        for i in first..points.len() {
            for j in first..i {
                let (a, b) = (points[i], points[j]);
                let cost = |k: usize, p: T| -> f64 {
                    neighbours[k]
                        .iter()
                        .filter(|&&(n, _)| n != i && n != j)
                        .map(|&(n, weight)| weight * distance(points[n], p))
                        .sum()
                };
                if cost(i, b) + cost(j, a) < cost(i, a) + cost(j, b) {
                    points.swap(i, j);
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

/// Arrange busy rings by calls. On small rings the few steps that a swap
/// saves rarely justify breaking reading order. Keep numbered bands in
/// sequence and the first arc at twelve o'clock.
pub(super) fn arc_order(group: &Group) -> Vec<usize> {
    let n = group.sectors.len();
    let mut order: Vec<_> = (0..n).collect();
    let links = group.traces.iter().filter(|e| e.from != e.to).count();
    // Methods of the same type share a band, so keep those families together.
    if n >= 8
        && links >= n
        && !group.sectors.iter().all(|s| s.kind == "group")
        && group.sectors.iter().all(|s| s.owner.is_none())
    {
        let mut slots = order.clone();
        let adjacent = group.traces.iter().map(|e| (e.from, e.to, 1.));
        shorten(&mut slots, adjacent, 1, |a, b| {
            let steps = a.abs_diff(b);
            steps.min(n - steps) as f64
        });
        order.sort_by_key(|&i| slots[i]);
    }
    order
}

/// The chart and all routes that reach its rim use this exact ordering.
pub fn detail_order(group: &Group) -> Vec<usize> {
    if group.functions == 0 || group.sectors.is_empty() {
        return group.nodes.clone();
    }
    arc_order(group)
        .into_iter()
        .flat_map(|i| group.sectors[i].nodes.iter().copied())
        .collect()
}

fn place(
    x: f64,
    y: f64,
    sizes: &[f64],
    links: &[(usize, usize, f64)],
    phase: f64,
    compact: bool,
) -> Vec<Disk> {
    let area = PI * sizes.iter().map(|w| w * w).sum::<f64>();
    let size = (x * y * 1.65 / area).sqrt().min(x.min(y) * 0.52);
    let mut points: Vec<_> = (0..sizes.len())
        .map(|i| {
            let a = 137.507764 * i as f64 + phase;
            let p = polar(((i as f64 + 0.15) / sizes.len() as f64).sqrt(), a);
            Point(p.0 * x, p.1 * y)
        })
        .collect();
    shorten(&mut points, links.iter().copied(), 0, |a, b| {
        (a.0 - b.0).hypot(a.1 - b.1)
    });
    let mut disks: Vec<_> = points
        .into_iter()
        .zip(sizes)
        .map(|(p, scale)| Disk { p, r: size * scale })
        .collect();

    // Start on a sunflower spiral. Linked disks drift towards one another,
    // then settle with enough room between them for the passing curves.
    let unit = spacing(disks.len());
    let mut gap = if compact {
        18.
    } else {
        (size * 0.33).clamp(21. * unit, 64. * unit)
    };
    for pass in 0..360 {
        if pass < 80 {
            if compact {
                for d in &mut disks {
                    d.p.0 *= 0.95;
                    d.p.1 *= 0.95;
                }
            }
            for &(from, to, weight) in links {
                let (a, b) = (disks[from].p, disks[to].p);
                let pull = 0.0013 * weight;
                let (dx, dy) = ((b.0 - a.0) * pull, (b.1 - a.1) * pull);
                disks[from].p = Point(a.0 + dx, a.1 + dy);
                disks[to].p = Point(b.0 - dx, b.1 - dy);
            }
        }
        let mut overlap: f64 = 0.;
        for i in 0..disks.len() {
            let (before, rest) = disks.split_at_mut(i);
            let a = &mut rest[0];
            for b in before {
                let (dx, dy) = (b.p.0 - a.p.0, b.p.1 - a.p.1);
                let d = dx.hypot(dy).max(0.001);
                let excess = a.r + b.r + gap - d;
                if excess <= 0. {
                    continue;
                }
                overlap = overlap.max(excess);
                let shift = excess * 0.52 / d;
                a.p.0 -= dx * shift;
                a.p.1 -= dy * shift;
                b.p.0 += dx * shift;
                b.p.1 += dy * shift;
            }
        }
        if !compact {
            for d in &mut disks {
                d.p.0 = d.p.0.clamp(d.r - x, x - d.r);
                d.p.1 = d.p.1.clamp(d.r - y, y - d.r);
            }
        }
        if pass >= 80 && overlap < 0.1 {
            break;
        }
        if pass > 100 && pass % 40 == 0 {
            for d in &mut disks {
                d.r *= 0.965;
            }
            gap = (gap * 0.965).max(18. * unit);
        }
    }
    if compact {
        centre_inset(&mut disks);
    }
    disks
}

// The furthest rim sets the scale of the entire inset. Approximate the
// centre of the enclosing circle by moving towards that disk in shrinking
// steps. Translating all disks together preserves the gaps between them.
fn centre_inset(disks: &mut [Disk]) {
    let reach = |d: &Disk| d.p.0.hypot(d.p.1) + d.r;
    for step in 2..=121 {
        let furthest = disks
            .iter()
            .max_by(|a, b| reach(a).total_cmp(&reach(b)))
            .unwrap()
            .p;
        for d in &mut *disks {
            d.p.0 -= furthest.0 / f64::from(step);
            d.p.1 -= furthest.1 / f64::from(step);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_type_maps_use_the_inset_and_leave_room_for_calls() {
        for n in [2, 3, 8, 24] {
            let mut sizes = vec![0.24; n];
            sizes[0] = 1.;
            sizes[1] = 0.57;
            let links: Vec<_> = (1..n).map(|to| (0, to, 1.)).collect();
            let disks = place(544., 465., &sizes, &links, 40., true);
            let reach = |d: &Disk| d.p.0.hypot(d.p.1) + d.r;
            for (i, a) in disks.iter().enumerate() {
                for b in &disks[..i] {
                    assert!((b.p.0 - a.p.0).hypot(b.p.1 - a.p.1) - a.r - b.r >= 16.);
                }
            }
            if n == 2 {
                // With just two different sizes their outer rims should
                // be equally far from the centre of the module.
                assert!((reach(&disks[0]) - reach(&disks[1])).abs() < 4.);
            }
        }
    }

    #[test]
    fn dense_layouts_keep_a_corridor_between_every_pair_of_disks() {
        for canvas in [Canvas::Square, Canvas::Poster, Canvas::Wallpaper] {
            let (w, h) = canvas.dimensions();
            let (x, y) = (w / 2. - 56., h / 2. - 135.);
            for n in [2, 4, 10, 19, 33, 44, 101, 135, 362, 600] {
                let links: Vec<_> = (1..n).map(|to| (0, to, 300_f64.ln_1p())).collect();
                for equal in [true, false] {
                    let sizes: Vec<_> = (0..n)
                        .map(|i| {
                            if equal {
                                1.
                            } else {
                                1. - 0.72 * i as f64 / n as f64
                            }
                        })
                        .collect();
                    let disks = place(x, y, &sizes, &links, 40., false);
                    for (i, d) in disks.iter().enumerate() {
                        assert!(d.p.0.abs() + d.r <= x + 0.01);
                        assert!(d.p.1.abs() + d.r <= y + 0.01);
                        for b in &disks[..i] {
                            let gap = (b.p.0 - d.p.0).hypot(b.p.1 - d.p.1) - b.r - d.r;
                            assert!(
                                gap >= 16. * spacing(n),
                                "{n} disks leave too little space for ports: {gap}"
                            );
                        }
                    }
                }
            }
        }
    }
}
