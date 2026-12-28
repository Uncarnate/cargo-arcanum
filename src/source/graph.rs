//! A conservative, source-level call graph. A path must identify one written
//! function. Do not match a method by its last name somewhere else in the crate.
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

use super::{Item, Role, calls::Import};

#[derive(Clone)]
pub struct Node<'a> {
    // Keep the index in the complete drawing inside every nested circle.
    pub id: usize,
    pub path: String,
    pub module: String,
    pub item: &'a Item,
    pub owner: Option<&'a Item>,
    /// The declaration, when an impl written elsewhere resolves uniquely.
    pub declaration: Option<String>,
}

impl Node<'_> {
    pub fn owner_path(&self) -> Option<&str> {
        self.owner.map(|_| parent(&self.path))
    }

    /// The enclosing type for a method, or the module for a free function.
    pub fn scope(&self) -> &str {
        self.owner_path().unwrap_or(&self.module)
    }

    pub fn implementation(&self) -> Option<&str> {
        let ty = self.owner?.ty.as_ref()?;
        ty.impls.get(self.item.impl_index?).map(String::as_str)
    }
}

pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub count: usize,
}

pub struct Graph<'a> {
    pub scope: String,
    // Shared by the project and its modules. A library and a binary
    // can be separate crate roots within one Cargo package.
    pub(super) cargo: Rc<BTreeMap<String, &'static str>>,
    pub nodes: Vec<Node<'a>>,
    pub edges: Vec<Edge>,
}

fn parent(path: &str) -> &str {
    path.rsplit_once("::").map_or("", |(p, _)| p)
}

fn join(base: &str, path: &str) -> String {
    if base.is_empty() {
        path.into()
    } else if path.is_empty() {
        base.into()
    } else {
        format!("{base}::{path}")
    }
}

fn inside(path: &str, base: &str) -> bool {
    path == base
        || path
            .strip_prefix(base)
            .is_some_and(|rest| rest.starts_with("::"))
}

/// Resolve self, super and crate relative to the declaring module, including
/// inside grouped imports. Stop at the current Cargo target's root.
fn relative(module: &str, root: &str, path: &str) -> Option<String> {
    let mut base = module;
    let mut parts = path.split("::").peekable();
    match parts.next()? {
        "crate" => base = root,
        "self" => {}
        "super" => {
            base = parent(base);
            while parts.next_if_eq(&"super").is_some() {
                base = parent(base);
            }
            if !inside(base, root) {
                return None;
            }
        }
        _ => return None,
    }
    Some(join(base, &parts.collect::<Vec<_>>().join("::")))
}

struct Index<'paths, 'a> {
    items: BTreeMap<&'paths str, &'a Item>,
    functions: BTreeMap<String, Option<usize>>,
    owners: BTreeMap<&'paths str, String>,
    crates: Vec<&'paths str>,
}

impl<'paths, 'a> Index<'paths, 'a> {
    fn build(paths: &'paths [(String, &'a Item)], nodes: &[&'paths (String, &'a Item)]) -> Self {
        let mut index = Self {
            items: paths.iter().map(|(p, i)| (p.as_str(), *i)).collect(),
            functions: BTreeMap::new(),
            owners: BTreeMap::new(),
            crates: paths
                .iter()
                .filter(|(_, item)| item.names.crate_root)
                .map(|(p, _)| p.as_str())
                .collect(),
        };
        for (id, (path, item)) in nodes.iter().enumerate() {
            if !item.names.function {
                continue;
            }
            index.insert(path.to_string(), id);
            // Keep a method in the sector where its impl was written. Also
            // index it under the type's original path for callers elsewhere.
            let owner = parent(path);
            let Some(ty) = index
                .items
                .get(owner)
                .and_then(|o| o.names.implementation.as_deref())
            else {
                continue;
            };
            let module = parent(owner);
            let imports: Vec<_> = index
                .items
                .get(module)
                .into_iter()
                .flat_map(|m| &m.names.imports)
                .collect();
            let names = index.candidates(module, ty, &imports);
            let mut types = names.iter().filter(|p| {
                index
                    .items
                    .get(p.as_str())
                    .is_some_and(|i| i.role == Role::Type && i.names.implementation.is_none())
            });
            if let Some(ty) = types.next()
                && types.next().is_none()
            {
                index.owners.insert(owner, ty.clone());
                index.insert(join(ty, &item.name), id);
            }
        }
        index
    }

    fn insert(&mut self, name: String, id: usize) {
        self.functions
            .entry(name)
            .and_modify(|slot| *slot = None)
            .or_insert(Some(id));
    }

    fn module<'p>(&self, path: &'p str) -> &'p str {
        let mut p = parent(path);
        while !p.is_empty() && self.items.get(p).is_none_or(|i| i.role != Role::Module) {
            p = parent(p);
        }
        p
    }

    fn external(&self, path: &str, names: &mut BTreeSet<String>) {
        if let Some((head, tail)) = path.split_once("::") {
            for other in &self.crates {
                if other.rsplit("::").next() == Some(head) {
                    names.insert(join(other, tail));
                }
            }
        }
    }

    fn candidates(&self, module: &str, path: &str, imports: &[&Import]) -> BTreeSet<String> {
        let root = self
            .crates
            .iter()
            .copied()
            .find(|p| inside(module, p))
            .unwrap_or(module);
        if let Some(full) = relative(module, root, path) {
            return BTreeSet::from([full]);
        }
        let (head, tail) = path.split_once("::").unwrap_or((path, ""));
        let mut names = BTreeSet::new();
        let explicit = imports.iter().any(|i| i.alias.as_deref() == Some(head));
        if !explicit {
            names.insert(join(module, path));
            self.external(path, &mut names);
        }
        for import in imports {
            let rest = match &import.alias {
                Some(alias) if alias == head => tail,
                None if !explicit => path,
                _ => continue,
            };
            let base = relative(module, root, &import.path);
            if let Some(base) = base {
                names.insert(join(&base, rest));
            } else {
                let p = join(&import.path, rest);
                names.insert(join(module, &p));
                names.insert(join(root, &p));
                self.external(&p, &mut names);
            }
        }
        names
    }

    /// Follow named re-exports. A cycle, competing targets or an unresolved
    /// path leaves a gap in the drawing instead of inventing a destination.
    fn resolve(&self, mut pending: BTreeSet<String>) -> Option<usize> {
        let mut found = None;
        let mut visited = BTreeSet::new();
        while let Some(name) = pending.pop_first() {
            if visited.contains(&name) {
                continue;
            }
            if let Some(target) = self.functions.get(&name) {
                let target = (*target)?;
                if found.is_some_and(|prior| prior != target) {
                    return None;
                }
                found = Some(target);
                continue;
            }
            let module = self.module(&name);
            let Some(scope) = self.items.get(module) else {
                continue;
            };
            let path = &name[module.len() + 2..];
            let head = path.split("::").next();
            let aliases: Vec<_> = scope
                .names
                .imports
                .iter()
                .filter(|i| i.alias.as_deref() == head)
                .collect();
            if !aliases.is_empty() {
                // Also bound pathological aliases which lengthen their own path.
                if visited.len() >= 32 {
                    return None;
                }
                pending.extend(self.candidates(module, path, &aliases));
            }
            visited.insert(name);
        }
        found
    }

    fn outgoing(&self, path: &str, caller: &Item) -> Vec<usize> {
        let module = self.module(path);
        let imports: Vec<_> = self
            .items
            .get(module)
            .into_iter()
            .flat_map(|m| &m.names.imports)
            .collect();
        caller
            .names
            .calls
            .iter()
            .filter_map(|call| {
                if let Some(method) = call.path.strip_prefix("Self::") {
                    let owner = parent(path);
                    return self
                        .functions
                        .get(&join(owner, method))
                        .or_else(|| self.functions.get(&join(self.owners.get(owner)?, method)))
                        .copied()
                        .flatten();
                }
                let local;
                let visible = if call.imports.is_empty() {
                    &imports
                } else {
                    local = imports
                        .iter()
                        .copied()
                        .filter(|i| !i.shadowed_by(&call.imports))
                        .chain(call.imports.iter())
                        .collect();
                    &local
                };
                self.resolve(self.candidates(module, &call.path, visible))
            })
            .collect()
    }
}

impl<'a> Graph<'a> {
    /// Use every item on this sheet to seed its margin.
    pub fn bands(&self) -> [u32; 32] {
        Item::combine_bands([0; 32], self.nodes.iter().map(|n| n.item))
    }

    /// Internal calls are already in the circle's spoke order. Preserve
    /// each node's project-wide ID for connections through its rim.
    pub fn circle(&self, scope: &str, order: &[usize], edges: Vec<Edge>) -> Self {
        Self {
            nodes: order.iter().map(|&i| self.nodes[i].clone()).collect(),
            edges,
            scope: scope.into(),
            cargo: Rc::clone(&self.cargo),
        }
    }

    /// Choose a whole project, a subtree, or a function and its direct neighbours.
    pub fn new(root: &'a Item, selected: &str, neighbours: bool) -> Self {
        let paths = root.paths();
        let mut nodes: Vec<_> = paths
            .iter()
            .filter(|(_, item)| {
                item.names.function
                    || (item.role == Role::Module
                        && !item.children.iter().any(|c| {
                            c.role == Role::Module
                                || c.names.function
                                || c.children.iter().any(|m| m.names.function)
                        }))
            })
            .collect();
        // Direct members first, then each nested group as one continuous sector.
        nodes.sort_by(|a, b| parent(&a.0).split("::").cmp(parent(&b.0).split("::")));
        let index = Index::build(&paths, &nodes);
        let members: Vec<_> = nodes.iter().map(|(p, _)| inside(p, selected)).collect();
        let mut keep = members.clone();
        let mut edges = BTreeMap::new();
        for (from, (path, caller)) in nodes.iter().enumerate() {
            if !members[from] && !neighbours {
                continue;
            }
            for to in index.outgoing(path, caller) {
                if (members[from] && members[to]) || neighbours && (members[from] || members[to]) {
                    *edges.entry((from, to)).or_insert(0) += 1;
                    keep[from] = true;
                    keep[to] = true;
                }
            }
        }
        let mut remap = vec![None; nodes.len()];
        let prefix = root.root_prefix();
        let mut cargo = BTreeMap::new();
        for path in index.crates.iter().filter_map(|p| p.strip_prefix(&prefix)) {
            if let Some((package, _)) = path.rsplit_once("::") {
                cargo.insert(package.to_owned(), "package");
            }
            cargo.insert(path.to_owned(), "crate");
        }
        let nodes = (0..nodes.len())
            .filter(|&i| keep[i])
            .enumerate()
            .map(|(new, old)| {
                remap[old] = Some(new);
                let (path, item) = nodes[old];
                let module = if item.role == Role::Module {
                    path
                } else {
                    index.module(path)
                };
                Node {
                    id: new,
                    path: path.strip_prefix(&prefix).unwrap_or(path).into(),
                    module: module.strip_prefix(&prefix).unwrap_or("").into(),
                    owner: index
                        .items
                        .get(parent(path))
                        .copied()
                        .filter(|i| i.ty.is_some()),
                    declaration: index
                        .owners
                        .get(parent(path))
                        .and_then(|p| p.strip_prefix(&prefix))
                        .map(str::to_owned),
                    item,
                }
            })
            .collect();
        let edges = edges
            .into_iter()
            .filter_map(|((a, b), count)| {
                Some(Edge {
                    from: remap[a]?,
                    to: remap[b]?,
                    count,
                })
            })
            .collect();
        let scope = selected.strip_prefix(&prefix).unwrap_or("").to_owned();
        Self {
            cargo: Rc::new(cargo),
            scope,
            nodes,
            edges,
        }
    }
}
