//! A single item's syntax uses the same chart as a module's functions.
//! Keep one spoke per spelling in each band, in order of first appearance.
use std::collections::BTreeMap;

use super::{RIM, bezel, centre, meridian, ring_name, scope_color, spoke};
use crate::{
    source::{Item, Role},
    svg::*,
};

pub(in crate::art) fn draw(s: &mut Svg, item: &Item, path: &str) {
    let mut bands = BTreeMap::<Role, Vec<_>>::new();
    let mut counts = BTreeMap::new();
    let children = item
        .children
        .iter()
        .map(|child| (child.role, child.name.as_str()));
    let marks = item
        .marks
        .iter()
        .map(|mark| (mark.role, mark.label.as_str()));
    for (role, name) in children.chain(marks) {
        let count = counts.entry((role, name)).or_insert(0);
        if *count == 0 {
            bands.entry(role).or_default().push(name);
        }
        *count += 1;
    }

    let n = counts.len();
    bezel(s, n.max(1));
    let owner = path.rsplit_once("::").map_or("", |(owner, _)| owner);
    let color = scope_color(if item.is_function() { owner } else { path });
    let kind = if let Some(ty) = &item.ty {
        ty.kind
    } else if item.impl_index.is_some() {
        "method"
    } else {
        item.role.label()
    };
    let radius = if n == 0 { 375. } else { 205. };
    let band_color = |role| match role {
        Role::Function => scope_color(path),
        Role::Recur => color,
        Role::Module | Role::Type => GOLD,
        Role::Param => ROSE,
        Role::Local | Role::Use => SILVER,
        Role::Call => BLUE,
        Role::Loop | Role::Branch | Role::Arm => MAUVE,
        Role::Operator => SKY,
        Role::Literal => PEACH,
        Role::Variant => TEAL,
    };
    let colours: Vec<_> = bands
        .iter()
        .flat_map(|(&role, names)| std::iter::repeat_n(band_color(role), names.len()))
        .collect();
    s.subject(&item.name, kind, radius, |s| {
        centre(
            s,
            &item.name,
            radius,
            color,
            Some(kind),
            &colours,
            std::iter::once(item),
        );
    });
    if n == 0 {
        return;
    }

    let step = 360. / n as f64;
    let (ports, labels) = (253., RIM - 46.);
    if n <= 16 {
        s.repeat(n, 0., |s| meridian(s, ports, labels, step));
    }
    let mut start = 0;
    for (role, names) in bands {
        let title = match role {
            Role::Function if item.ty.is_some() => "method",
            Role::Local if item.ty.is_some() => "field",
            _ => role.label(),
        };
        let ink = colours[start];
        let end = start + names.len();
        ring_name(
            s,
            (title, title),
            (step * start as f64, step * end as f64),
            RIM,
            ink,
            false,
        );
        for (i, name) in (start..end).zip(names) {
            let angle = (i as f64 + 0.5) * step;
            let count = counts[&(role, name)];
            let text = match count {
                1 => name.to_owned(),
                count => format!("{name} × {count}"),
            };
            s.subject(name, title, 0., |s| {
                if count > 1 {
                    s.description(format_args!("{count} occurrences"));
                }
                spoke(
                    s,
                    (name, &text),
                    (ports, labels),
                    angle,
                    step,
                    ink,
                    Some(role),
                );
            });
        }
        start = end;
    }
}
