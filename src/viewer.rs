//! One offline HTML file. Store each nested map separately so zooming
//! into a circle only decodes the layers on the way to its functions.
use std::{collections::BTreeMap, fmt::Write};

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

use crate::{
    Args, art,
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
    include_str!("viewer/sidebar.js"),
    include_str!("viewer/search.js"),
    include_str!("viewer/motion.js"),
    include_str!("viewer/viewport.js"),
    include_str!("viewer/window.js"),
    include_str!("viewer/poster.js"),
    include_str!("viewer/export.js"),
);

pub fn render(
    root: &Item,
    name: &str,
    args: &Args,
    drawing: &str,
    graph: Option<&Graph<'_>>,
    overview: Option<&Atlas>,
    layers: &art::Layers,
) -> String {
    let theme = match args.theme {
        Theme::Mocha => "mocha",
        Theme::Latte => "latte",
        Theme::Ink => "ink",
    };
    let repository = svg::escape(env!("CARGO_PKG_REPOSITORY")).replace('"', "&quot;");
    let template = include_str!("viewer.html")
        .replace("__THEME__", theme)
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
    type_index(&mut html, root, name, graph);
    if let Some((graph, atlas)) = graph.zip(overview) {
        map_index(&mut html, root, graph, atlas, layers);
    } else if let Some(graph) = graph {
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

// Keep declarations separate from the call graph. A struct without any
// methods is searchable without adding a function or a call.
fn type_index(html: &mut String, root: &Item, selected: &str, graph: Option<&Graph<'_>>) {
    // Include the types of neighbours on a focused call chart as well.
    let mut owners = BTreeMap::new();
    if let Some(graph) = graph {
        for node in &graph.nodes {
            if let Some(owner) = node.owner_path() {
                let declaration = node.declaration.as_deref();
                owners.insert(owner, declaration);
                if let Some(path) = declaration {
                    owners.entry(path).or_insert(None);
                }
            }
        }
    }
    let paths = root.paths();
    let prefix = root.root_prefix();
    let mut types = BTreeMap::new();
    for (full, item) in &paths {
        let name = full.strip_prefix(&prefix).unwrap_or(full);
        let parent = name.rsplit_once("::").map(|(p, _)| p);
        if let Some(ty) = &item.ty {
            if !owners.contains_key(name)
                && full != selected
                && !full
                    .strip_prefix(selected)
                    .is_some_and(|p| p.starts_with("::"))
            {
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
                let mut record = json!({"kind": ty.kind, "impls": ty.impls, "methods": methods});
                if let Some(Some(declaration)) = owners.get(name) {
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
    for (i, (_, path)) in regions.paths.iter().enumerate() {
        if let Some(bytes) = layers.get(path) {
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
            "prefix": root.root_prefix(), "regions": regions.paths, "nodes": nodes, "empty": empty
        }),
    );
}
