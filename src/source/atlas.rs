//! A module contains its child modules, types and free functions. Methods
//! belong to a type. Single-sheet drawings can flatten these into bands.
use std::collections::{BTreeMap, BTreeSet};

use super::{Edge, Graph};

const BAND_SIZE: usize = 48;

pub struct Sector {
    pub name: String,
    pub path: String,
    pub owner: Option<String>,
    pub kind: &'static str,
    pub nodes: Vec<usize>,
}

pub struct Group {
    pub shows_children: bool,
    pub kind: &'static str,
    pub name: String,
    pub path: String,
    pub scope: String,
    pub nodes: Vec<usize>,
    pub functions: usize,
    pub internal: usize,
    pub sectors: Vec<Sector>,
    pub declarations: Vec<String>,
    pub traces: Vec<Edge>,
}

impl Group {
    pub fn is_cargo(&self) -> bool {
        matches!(self.kind, "crate" | "package")
    }

    pub fn framed(&self) -> bool {
        self.is_cargo() || self.kind == "type"
    }

    /// Only flat dials need an empty slot for a type with no methods.
    pub fn slots(&self) -> usize {
        self.nodes.len() + self.declarations.len()
    }
}

pub struct Atlas {
    /// Interactive maps can open each group. A single sheet needs to
    /// fit its functions and calls onto the visible dials.
    pub expand_modules: bool,
    pub scope: String,
    pub groups: Vec<Group>,
    /// One link per direction between siblings. Count the distinct function
    /// pairs that will be drawn as threads, even if a pair has many sites.
    pub links: Vec<Edge>,
}

/// Addresses for Find and the breadcrumb, including modules sharing a
/// circle. Zero denotes the whole drawing. Node IDs stay project-wide.
pub struct Regions {
    expand_modules: bool,
    pub paths: Vec<(usize, String)>,
    pub nodes: Vec<usize>,
}

impl Regions {
    fn record(
        &mut self,
        graph: &Graph<'_>,
        parent: usize,
        path: String,
        scope: &str,
        nodes: &[usize],
    ) {
        self.paths.push((parent, path));
        let id = self.paths.len();
        // Direct functions and empty-module markers belong here. A child
        // with its own address takes over its own nodes below.
        for &i in nodes {
            self.nodes[i] = id;
        }
        for part in bands(graph, scope, nodes, self.expand_modules) {
            if part.kind != "free" {
                self.record(graph, id, part.path(scope), &part.scope, &part.nodes);
            }
        }
    }
}

// None means a function declared in this very module.
fn child<'a>(path: &'a str, scope: &str) -> Option<&'a str> {
    let rest = if scope.is_empty() {
        path
    } else {
        path.strip_prefix(scope)?.strip_prefix("::")?
    };
    rest.split("::").next().filter(|s| !s.is_empty())
}

struct Part {
    name: String,
    scope: String,
    nodes: Vec<usize>,
    kind: &'static str,
}

impl Part {
    fn path(&self, parent: &str) -> String {
        if matches!(self.kind, "local" | "type") {
            self.scope.clone()
        } else if parent.is_empty() {
            self.name.clone()
        } else {
            format!("{parent}::{}", self.name)
        }
    }
}

fn partition(
    graph: &Graph<'_>,
    scope: &str,
    ids: impl ExactSizeIterator<Item = usize>,
    nested: bool,
    expand_modules: bool,
) -> Vec<Part> {
    // A map opened with --item starts at the selected circle. Drawing its
    // contents as siblings would put a child beside its own parent.
    if !nested && !scope.is_empty() {
        let is_type = graph.type_declaration(scope).is_some()
            || graph.nodes.iter().any(|n| n.owner_path() == Some(scope));
        if expand_modules || is_type {
            return vec![Part {
                name: scope.rsplit("::").next().unwrap().to_owned(),
                scope: scope.to_owned(),
                nodes: ids.collect(),
                kind: if is_type { "type" } else { "local" },
            }];
        }
    }
    let declarations = graph.symbols.declarations.get(scope).filter(|_| {
        expand_modules || !nested || ids.len() > BAND_SIZE || graph.cargo_kind(scope).is_some()
    });
    let mut by_name = BTreeMap::<_, Vec<_>>::new();
    for i in ids {
        by_name
            .entry(child(&graph.nodes[i].module, scope))
            .or_default()
            .push(i);
    }
    let mut parts = Vec::new();
    // A module may have declarations even when all functions live in
    // children. Reserve their places without creating call graph nodes.
    if declarations.is_some() {
        by_name.entry(None).or_default();
    }
    if let Some(ids) = by_name.remove(&None) {
        if nested && by_name.is_empty() && !expand_modules {
            return parts;
        }
        let file = graph.root_file(scope);
        if nested && (file.is_none() || by_name.is_empty()) {
            let mut methods = BTreeMap::<_, Vec<_>>::new();
            for name in declarations.into_iter().flatten() {
                methods.entry(name.as_str()).or_default();
            }
            for i in ids {
                let node = &graph.nodes[i];
                match node.owner_path() {
                    // Stop at the type itself. Its methods stay on spokes.
                    Some(owner) if owner != scope => methods.entry(owner).or_default().push(i),
                    None if node.item.is_function() => parts.push(Part {
                        name: node.item.name.clone(),
                        scope: scope.to_owned(),
                        nodes: vec![i],
                        kind: "free",
                    }),
                    _ => {}
                }
            }
            for (path, nodes) in methods {
                parts.push(Part {
                    name: path.rsplit("::").next().unwrap().to_owned(),
                    scope: path.to_owned(),
                    nodes,
                    kind: "type",
                });
            }
        } else {
            // A standalone sheet has no enclosing ring to put them in.
            let name = file.unwrap_or_else(|| scope.rsplit("::").next().unwrap());
            // Only a flat sheet needs numbered dials for long lists.
            let bands = if !expand_modules && file.is_some() && by_name.is_empty() {
                ids.len().div_ceil(BAND_SIZE).max(1)
            } else {
                1
            };
            let size = ids.len().div_ceil(bands);
            for i in 0..bands {
                parts.push(Part {
                    name: if bands == 1 {
                        name.to_owned()
                    } else {
                        format!("{name} · {}/{bands}", i + 1)
                    },
                    scope: scope.to_owned(),
                    nodes: ids[i * size..((i + 1) * size).min(ids.len())].to_vec(),
                    kind: if file.is_some() { "group" } else { "local" },
                });
            }
        }
    }

    // A boundary in the source is a boundary on the map. Combining even
    // two neighbouring crates would hide calls between them inside a circle.
    for (name, nodes) in by_name {
        let name = name.unwrap().to_owned();
        let scope = if scope.is_empty() {
            name.clone()
        } else {
            format!("{scope}::{name}")
        };
        parts.push(Part {
            name,
            scope,
            nodes,
            kind: "child",
        });
    }
    parts
}

fn bands(graph: &Graph<'_>, scope: &str, nodes: &[usize], expand_modules: bool) -> Vec<Part> {
    partition(graph, scope, nodes.iter().copied(), true, expand_modules)
}

fn sectors(graph: &Graph<'_>, part: &Part, expand_modules: bool) -> Vec<Sector> {
    let parts = if matches!(part.kind, "type" | "free") {
        Vec::new()
    } else {
        bands(graph, &part.scope, &part.nodes, expand_modules)
    };
    if parts.is_empty() {
        // A leaf has no enclosing bands to label. Each sector is a single
        // function, whose path and inscription come from the graph itself.
        return part
            .nodes
            .iter()
            .map(|&i| {
                let node = &graph.nodes[i];
                Sector {
                    name: node.item.name.clone(),
                    path: node.path.clone(),
                    owner: node.owner_path().map(str::to_owned),
                    kind: "member",
                    nodes: vec![i],
                }
            })
            .collect();
    }
    parts
        .into_iter()
        .map(|p| Sector {
            owner: None,
            kind: p.kind,
            path: p.path(&part.scope),
            name: p.name,
            nodes: p.nodes,
        })
        .collect()
}

fn links(counts: BTreeMap<(usize, usize), usize>) -> Vec<Edge> {
    counts
        .into_iter()
        .map(|((from, to), count)| Edge { from, to, count })
        .collect()
}

impl Atlas {
    pub fn new(graph: &Graph<'_>, expand_modules: bool) -> Self {
        Self::within(graph, None, expand_modules)
    }

    /// Follow the same partitions as the artwork, without cloning subgraphs
    /// or recounting calls. Only the drawing needs the edges of each group.
    pub fn regions(&self, graph: &Graph<'_>) -> Regions {
        let mut regions = Regions {
            expand_modules: self.expand_modules,
            paths: Vec::new(),
            nodes: vec![0; graph.nodes.len()],
        };
        for group in &self.groups {
            regions.record(graph, 0, group.path.clone(), &group.scope, &group.nodes);
        }
        regions
    }

    /// A single child may contain every node. Looking one level further
    /// then needs only a new scope, with no change to function identities.
    pub fn within(graph: &Graph<'_>, parent: Option<&str>, expand_modules: bool) -> Self {
        // A function has a sigil inside its module or type. It doesn't
        // acquire a module of its own under --view constellation.
        let scope = match (parent, graph.nodes.as_slice()) {
            (Some(path), _) => path,
            (None, [node]) if node.item.is_function() && node.path == graph.scope => node.scope(),
            _ => &graph.scope,
        };
        let mut groups: Vec<_> = partition(
            graph,
            scope,
            0..graph.nodes.len(),
            parent.is_some(),
            expand_modules,
        )
        .into_iter()
        .map(|part| {
            let path = part.path(scope);
            Group {
                shows_children: false,
                kind: match part.kind {
                    "free" | "type" => part.kind,
                    _ => graph.cargo_kind(&path).unwrap_or("module"),
                },
                functions: part
                    .nodes
                    .iter()
                    .filter(|&&i| graph.nodes[i].item.is_function())
                    .count(),
                sectors: sectors(graph, &part, expand_modules),
                declarations: Vec::new(),
                path,
                name: part.name,
                scope: part.scope,
                nodes: part.nodes,
                internal: 0,
                traces: Vec::new(),
            }
        })
        .collect();
        // A flat file can span several circles with the same scope.
        let mut labelled = BTreeSet::new();
        for group in &mut groups {
            if matches!(group.kind, "type" | "free") {
                continue;
            }
            if expand_modules {
                // A free function keeps its own sigil even when it is the
                // only item in a module. Empty modules have no inset.
                group.shows_children = group.sectors.iter().any(|s| s.kind != "member");
                continue;
            }
            let modules = group.sectors.iter().any(|s| s.kind == "child");
            group.shows_children = modules && (group.nodes.len() > BAND_SIZE || group.is_cargo());
            if group.shows_children || !labelled.insert(&group.scope) {
                continue;
            }
            let declarations = &graph.symbols.declarations;
            let direct = declarations.get(&group.scope).into_iter().flatten();
            let prefix = format!("{}::", group.scope);
            let nested = declarations
                .range(prefix.clone()..)
                .take_while(|(path, _)| group.scope != scope && path.starts_with(&prefix))
                .flat_map(|(_, names)| names);
            group.declarations.extend(direct.chain(nested).cloned());
        }
        groups.sort_by_key(|g| std::cmp::Reverse(g.functions));

        let mut positions = vec![(0, 0); graph.nodes.len()];
        for (i, group) in groups.iter().enumerate() {
            for (j, sector) in group.sectors.iter().enumerate() {
                for &node in &sector.nodes {
                    positions[node] = (i, j);
                }
            }
        }
        let mut outside = BTreeMap::new();
        let mut inside = vec![BTreeMap::new(); groups.len()];
        for e in &graph.edges {
            let (from, a) = positions[e.from];
            let (to, b) = positions[e.to];
            if from == to {
                *inside[from].entry((a, b)).or_default() += e.count;
                groups[from].internal += e.count;
            } else {
                *outside.entry((from, to)).or_default() += 1;
            }
        }
        for (group, counts) in groups.iter_mut().zip(inside) {
            group.traces = links(counts);
            if group.functions == 0 && group.sectors.first().is_some_and(|s| s.kind == "member") {
                group.sectors.clear();
            }
        }
        Self {
            expand_modules,
            scope: scope.to_owned(),
            groups,
            links: links(outside),
        }
    }
}
