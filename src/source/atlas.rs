//! Each function belongs to one circle. The next level of the module tree
//! supplies its named bands, and leaf sectors order individual functions.
use std::collections::BTreeMap;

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
    /// Only Cargo boundaries get a hexagon. A plain module, including
    /// the local functions of a crate, keeps its circular frame.
    pub cargo: Option<&'static str>,
    pub name: String,
    pub path: String,
    pub scope: String,
    pub nodes: Vec<usize>,
    pub functions: usize,
    pub internal: usize,
    pub sectors: Vec<Sector>,
    pub traces: Vec<Edge>,
}

impl Group {
    /// A crate previews its modules even on a small map. Smaller modules
    /// have room to show their individual functions directly.
    pub fn shows_children(&self) -> bool {
        (self.nodes.len() > BAND_SIZE || self.cargo.is_some())
            && self.sectors.iter().any(|sector| sector.kind == "child")
    }
}

pub struct Atlas {
    pub scope: String,
    pub groups: Vec<Group>,
    /// One link per direction between siblings. Count the distinct function
    /// pairs that will be drawn as threads, even if a pair has many sites.
    pub links: Vec<Edge>,
}

/// Addresses for Find and the breadcrumb, including modules sharing a
/// circle. Zero denotes the whole drawing. Node IDs stay project-wide.
pub struct Regions {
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
        let parts = bands(graph, scope, nodes);
        if parts.is_empty() {
            for &i in nodes {
                self.nodes[i] = id;
            }
            return;
        }
        for part in parts {
            self.record(graph, id, part.path(scope), &part.scope, &part.nodes);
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
}

impl Part {
    fn path(&self, parent: &str) -> String {
        if parent.is_empty() {
            self.name.clone()
        } else {
            format!("{parent}::{}", self.name)
        }
    }
}

fn partition(graph: &Graph<'_>, scope: &str, ids: impl IntoIterator<Item = usize>) -> Vec<Part> {
    let mut by_name = BTreeMap::<_, Vec<_>>::new();
    for i in ids {
        by_name
            .entry(child(&graph.nodes[i].module, scope))
            .or_default()
            .push(i);
    }
    let mut parts = Vec::new();
    if let Some(ids) = by_name.remove(&None) {
        let name = if scope.is_empty() { "crate" } else { "self" };
        let bands = if by_name.is_empty() {
            ids.len().div_ceil(BAND_SIZE)
        } else {
            1
        };
        for (i, chunk) in ids.chunks(ids.len().div_ceil(bands)).enumerate() {
            parts.push(Part {
                name: if bands == 1 {
                    name.to_owned()
                } else {
                    format!("{name} · {}/{bands}", i + 1)
                },
                scope: scope.to_owned(),
                nodes: chunk.to_vec(),
            });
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
        parts.push(Part { name, scope, nodes });
    }
    parts
}

fn bands(graph: &Graph<'_>, scope: &str, nodes: &[usize]) -> Vec<Part> {
    let parts = partition(graph, scope, nodes.iter().copied());
    if matches!(parts.as_slice(), [only] if only.scope == scope) {
        Vec::new()
    } else {
        parts
    }
}

fn sectors(graph: &Graph<'_>, part: &Part) -> Vec<Sector> {
    let parts = bands(graph, &part.scope, &part.nodes);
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
            kind: if part.scope == p.scope {
                "group"
            } else {
                "child"
            },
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
    pub fn new(graph: &Graph<'_>) -> Self {
        Self::within(graph, &graph.scope)
    }

    /// Follow the same partitions as the artwork, without cloning subgraphs
    /// or recounting calls. Only the drawing needs the edges of each group.
    pub fn regions(&self, graph: &Graph<'_>) -> Regions {
        let mut regions = Regions {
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
    pub fn within(graph: &Graph<'_>, scope: &str) -> Self {
        let mut groups: Vec<_> = partition(graph, scope, 0..graph.nodes.len())
            .into_iter()
            .map(|part| {
                let path = part.path(scope);
                Group {
                    cargo: graph.cargo.get(&path).copied(),
                    functions: part
                        .nodes
                        .iter()
                        .filter(|&&i| graph.nodes[i].item.is_function())
                        .count(),
                    sectors: sectors(graph, &part),
                    path,
                    name: part.name,
                    scope: part.scope,
                    nodes: part.nodes,
                    internal: 0,
                    traces: Vec::new(),
                }
            })
            .collect();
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
            if group.functions == 0 && group.sectors[0].kind == "member" {
                group.sectors.clear();
            }
        }
        Self {
            scope: scope.to_owned(),
            groups,
            links: links(outside),
        }
    }
}
