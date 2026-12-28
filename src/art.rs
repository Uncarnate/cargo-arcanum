//! A shared chart for source items, function calls and module maps.
mod chart;
mod curve;
mod glyph;
mod layout;
mod margin;
mod overview;
mod routes;

/// Compressed circle interiors for the offline viewer, keyed by module path.
pub type Layers = std::collections::BTreeMap<String, Vec<u8>>;

use crate::{
    source::{Atlas, Graph, Item},
    svg::*,
};

/// Reuse the print ornaments for a circle chosen after the HTML opens.
pub fn poster_border(root: &Item) -> String {
    let mut s = Svg::new(Theme::Mocha);
    s.sector_prefix = "border";
    s.group("poster", |s| {
        margin::draw(s, &root.bands(), root.weight(), Canvas::Poster, |_| {});
    });
    s.finish("", Canvas::Poster, false)
}

pub fn portrait(
    item: &Item,
    name: &str,
    path: &str,
    canvas: Canvas,
    theme: Theme,
    background: bool,
) -> String {
    let mut s = Svg::new(theme);
    margin::heading(&mut s, name, canvas);
    margin::draw(&mut s, &item.bands(), item.weight(), canvas, |s| {
        s.group("plot", |s| {
            s.group("syntax", |s| chart::syntax(s, item, path))
        })
    });
    s.finish(name, canvas, background)
}

pub fn calls(
    graph: &Graph<'_>,
    name: &str,
    atlas: Option<&Atlas>,
    layers: Option<&mut Layers>,
    canvas: Canvas,
    theme: Theme,
    background: bool,
) -> String {
    let mut s = Svg::new(theme);
    margin::heading(&mut s, name, canvas);
    if let Some(atlas) = atlas {
        overview::draw(&mut s, atlas, graph, canvas, layers);
    } else {
        let weight = graph.nodes.iter().map(|node| node.item.weight()).sum();
        margin::draw(&mut s, &graph.bands(), weight, canvas, |s| {
            s.group("plot", |s| chart::draw(s, name, graph, None))
        });
    }
    s.finish(name, canvas, background)
}

/// Carry a scope's ink from a miniature to its full circle. Step by
/// at least one colour for each segment so a type differs from its module.
fn scope_color(path: &str) -> &'static str {
    const INKS: [&str; 8] = [MAUVE, BLUE, TEAL, PEACH, ROSE, SKY, GOLD, SILVER];
    let mut index = 6;
    for segment in path
        .split("::")
        .filter(|s| !matches!(*s, "" | "crate" | "self"))
    {
        let code = segment
            .bytes()
            .fold(0_u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b)));
        index = (index + 1 + code as usize % (INKS.len() - 1)) % INKS.len();
    }
    INKS[index]
}

fn summary(graph: &Graph<'_>) -> String {
    let functions = graph.nodes.iter().filter(|n| n.item.is_function()).count();
    let sites: usize = graph.edges.iter().map(|e| e.count).sum();
    match sites {
        0 => format!("{functions} fn"),
        1 => format!("{functions} fn · 1 call site"),
        _ => format!("{functions} fn · {sites} call sites"),
    }
}

fn diamond(s: &mut Svg, p: Point, w: f64, h: f64, color: &str) {
    let Point(x, y) = p;
    s.fill(
        format_args!(
            "M{}L{} {} {}Z",
            Point(x, y - h),
            Point(x + w, y),
            Point(x, y + h),
            Point(x - w, y)
        ),
        color,
    );
}

fn star(s: &mut Svg, p: Point, r: f64, color: &str) {
    s.at(p, 0., r / 10., |s| {
        s.fill("M0 -10Q1 -1 8 0Q1 1 0 10Q-1 1 -8 0Q-1 -1 0 -10Z", color);
    });
}
