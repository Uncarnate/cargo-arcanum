//! One offline HTML file. Store each nested map separately so zooming
//! into a circle only decodes the layers on the way to its functions.
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

use crate::{
    art,
    source::{Atlas, Graph, Item},
    svg::{self, Theme},
};

// One script so the viewer works from a file URL, with no build tools
// or requests for neighbouring JavaScript files.
const SCRIPT: &str = concat!(
    include_str!("viewer.js"),
    include_str!("viewer/detail.js"),
    include_str!("viewer/inset.js"),
    include_str!("viewer/lens.js"),
    include_str!("viewer/render.js"),
    include_str!("viewer/trace.js"),
    include_str!("viewer/signature.js"),
    include_str!("viewer/sidebar.js"),
    include_str!("viewer/search.js"),
    include_str!("viewer/motion.js"),
    include_str!("viewer/viewport.js"),
    include_str!("viewer/window.js"),
    include_str!("viewer/poster.js"),
    include_str!("viewer/size.js"),
    include_str!("viewer/pdf.js"),
    include_str!("viewer/png.js"),
    include_str!("viewer/export.js"),
);

pub fn render(
    root: &Item,
    name: &str,
    theme: Theme,
    drawing: &str,
    graph: &Graph<'_>,
    overview: Option<&Atlas>,
    layers: &art::Layers,
) -> String {
    let theme = match theme {
        Theme::Mocha => "mocha",
        Theme::Latte => "latte",
        Theme::Ink => "ink",
    };
    let repository = svg::escape(env!("CARGO_PKG_REPOSITORY")).replace('"', "&quot;");
    let template = include_str!("viewer.html")
        .replace("__THEME__", theme)
        .replace("__SMALLEST__", &layers.smallest.to_string())
        .replace("__REPOSITORY__", &repository);
    let (header, rest) = template
        .split_once("__ARTWORK__")
        .expect("SVG insertion point");
    let (controls, footer) = rest.split_once("__INDEX__").expect("index insertion point");
    let escaped = svg::escape(name);
    let mut html = header.replace("__NAME__", &escaped);
    html.push_str(drawing);
    html.push_str(&controls.replace("__NAME__", &escaped));
    writeln!(
        html,
        r#"<script type="image/svg+xml" id="poster-border">{}</script>"#,
        art::poster_border(root)
    )
    .unwrap();
    embed(&mut html, "latte", json!(BTreeMap::from(svg::LATTE)));
    embed(&mut html, "pdf-font", pdf_font());
    type_index(&mut html, root, graph);
    if let Some(atlas) = overview {
        map_index(&mut html, root, graph, atlas, layers);
    } else {
        let signatures: Vec<_> = graph
            .nodes
            .iter()
            .filter_map(|n| n.item.signature().map(|sig| (&n.path, sig)))
            .collect();
        embed(&mut html, "signatures", json!(signatures));
    }
    html.push_str(&footer.replace("__SCRIPT__", SCRIPT));
    html
}

// PDF addresses letters by glyph ID. Share the SVG's embedded font and
// give the viewer the metrics so it doesn't need a TrueType parser.
fn pdf_font() -> Value {
    let font = rustybuzz::Face::from_slice(svg::ALMENDRA, 0).expect("bundled Almendra");
    let mut glyphs = BTreeMap::new();
    for subtable in font.tables().cmap.unwrap().subtables {
        if subtable.is_unicode() {
            subtable.codepoints(|code| {
                if let Some(ch) = char::from_u32(code)
                    && let Some(glyph) = font.glyph_index(ch)
                {
                    glyphs.insert(
                        ch,
                        (glyph.0, font.glyph_hor_advance(glyph).unwrap_or_default()),
                    );
                }
            });
        }
    }
    let b = font.global_bounding_box();
    json!({
        "glyphs": glyphs, "bbox": [b.x_min, b.y_min, b.x_max, b.y_max],
        "ascent": font.ascender(), "descent": font.descender(),
        "cap": font.capital_height().unwrap_or(font.ascender()), "angle": font.italic_angle()
    })
}

// Keep declarations separate from the call graph. A struct without any
// methods is searchable without adding a function or a call.
fn type_index(html: &mut String, root: &Item, graph: &Graph<'_>) {
    // Include the types of neighbours on a focused call chart as well.
    let mut owners: BTreeSet<_> = graph.nodes.iter().filter_map(|n| n.owner_path()).collect();
    for (site, ty) in &graph.symbols.impls {
        if graph.contains(site) || owners.contains(site.as_str()) {
            owners.insert(ty);
        }
    }
    let paths = root.paths();
    let prefix = root.root_prefix();
    let mut types = BTreeMap::new();
    for (full, item) in &paths {
        let name = full.strip_prefix(&prefix).unwrap_or(full);
        let parent = name.rsplit_once("::").map(|(p, _)| p);
        if let Some(ty) = &item.ty {
            if !graph.contains(name) && !owners.contains(name) {
                continue;
            }
            // Associated type aliases belong to the impl, not the module.
            if item.impl_index.is_some() || parent.is_some_and(|p| types.contains_key(p)) {
                continue;
            }
            types.insert(name, (ty, Vec::new()));
        } else if item.is_function()
            && let Some((_, methods)) = parent.and_then(|p| types.get_mut(p))
        {
            methods.push((name, item.impl_index));
        }
    }
    if !types.is_empty() {
        let data = types
            .into_iter()
            .map(|(name, (ty, methods))| {
                let headers: Vec<_> = ty.impls.iter().map(|block| &block.header).collect();
                let mut record = json!({"kind": ty.kind, "impls": headers, "methods": methods});
                if let Some(traits) = graph.symbols.traits.get(name) {
                    record["traits"] = json!(traits);
                }
                if let Some(visibility) = &ty.visibility {
                    record["visibility"] = json!(visibility);
                }
                if let Some(declaration) = graph.symbols.impls.get(name) {
                    record["declaration"] = json!(declaration);
                }
                (name, record)
            })
            .collect();
        embed(html, "types", data);
    }
}

fn embed(html: &mut String, id: &str, value: Value) {
    // A file name can contain markup. Keep the JSON inside its data block.
    let data = value.to_string().replace('<', "\\u003c");
    writeln!(
        html,
        r#"<script type="application/json" id="{id}">{data}</script>"#
    )
    .unwrap();
}

fn map_index(
    html: &mut String,
    root: &Item,
    graph: &Graph<'_>,
    atlas: &Atlas,
    layers: &art::Layers,
) {
    let regions = atlas.regions(graph);
    // The same compact table serves both directions. Do not add out-of-scope
    // names to a focused file just because a signature refers to them.
    let ids: BTreeMap<_, _> = regions
        .paths
        .iter()
        .enumerate()
        .map(|(i, (_, p))| (p, i + 1))
        .collect();
    let mentions: Vec<_> = graph
        .symbols
        .mentions
        .iter()
        .filter_map(|(node, m)| {
            Some((node, *ids.get(&m.path)?, m.start, m.end, u8::from(m.output)))
        })
        .collect();
    for (i, (_, path)) in regions.paths.iter().enumerate() {
        if let Some(bytes) = layers.circles.get(path) {
            write!(
                html,
                r#"<script type="application/octet-stream" id="layer-{}">"#,
                i + 1
            )
            .unwrap();
            STANDARD.encode_string(bytes, html);
            html.push_str("</script>\n");
        }
    }
    let nodes: Vec<_> = graph
        .nodes
        .iter()
        .map(|n| (&n.path, regions.nodes[n.id], n.item.signature()))
        .collect();
    let empty: Vec<_> = graph
        .nodes
        .iter()
        .filter(|n| !n.item.is_function())
        .map(|n| n.id)
        .collect();
    embed(
        html,
        "index",
        json!({
            "prefix": root.root_prefix(), "regions": regions.paths, "nodes": nodes, "empty": empty,
            "mentions": mentions, "expanded": atlas.expand_modules
        }),
    );
}
