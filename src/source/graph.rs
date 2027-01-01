//! A conservative, source-level call graph. A path must identify one written
//! function. Do not match a method by its last name somewhere else in the crate.
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

use super::{
    Item, TypeInfo,
    calls::{Import, Mention},
};

#[derive(Clone)]
pub struct Node<'a> {
    // Keep the index in the complete drawing inside every nested circle.
    pub id: usize,
    pub path: String,
    pub module: String,
    pub item: &'a Item,
    pub owner: Option<&'a Item>,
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
        Some(&ty.impls.get(self.item.impl_index?)?.header)
    }
}

pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub count: usize,
}

/// Shared by the full map and every circle cut from it.
pub struct Symbols<'a> {
    cargo: BTreeMap<String, &'a Item>,
    types: BTreeMap<String, &'a TypeInfo>,
    /// Types without local methods need a place on the map but never
    /// become endpoints in the call graph.
    pub(super) declarations: BTreeMap<String, Vec<String>>,
    /// Written impl path to declaration, including impls with no methods.
    pub impls: BTreeMap<String, String>,
    /// Impl sites and the traits they implement. These are not call edges.
    pub traits: BTreeMap<String, BTreeSet<String>>,
    /// Resolved mentions in written signatures, separate from the call graph.
    pub mentions: Vec<(usize, Mention)>,
}

pub struct Graph<'a> {
    pub scope: String,
    pub symbols: Rc<Symbols<'a>>,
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
                .filter(|(_, item)| item.names.root_file.is_some())
                .map(|(p, _)| p.as_str())
                .collect(),
        };
        // Resolve an impl once, even when it only implements a marker trait.
        for (owner, item) in paths {
            let Some(ty) = item.names.implementation.as_deref() else {
                continue;
            };
            let module = parent(owner);
            let names = index.candidates(module, ty, &index.imports(module));
            let mut types = names.iter().filter(|p| {
                index
                    .items
                    .get(p.as_str())
                    .is_some_and(|i| i.ty.is_some() && i.names.implementation.is_none())
            });
            if let Some(ty) = types.next()
                && types.next().is_none()
            {
                index.owners.insert(owner, ty.clone());
            }
        }
        for (id, (path, item)) in nodes.iter().enumerate() {
            if !item.is_function() {
                continue;
            }
            index.insert(path.to_string(), id);
            // Source calls use the written path. Multiple functions with
            // that spelling leave the entry ambiguous as usual.
            if path.contains('@') {
                let written = path
                    .split("::")
                    .map(|p| p.split_once('@').map_or(p, |(name, _)| name))
                    .collect::<Vec<_>>()
                    .join("::");
                index.insert(written, id);
            }
            // Callers may name the original type instead of the impl site.
            if let Some(ty) = index.owners.get(parent(path)) {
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
        while !p.is_empty() && self.items.get(p).is_none_or(|i| !i.is_module()) {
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

    fn imports(&self, module: &str) -> Vec<&Import> {
        self.items
            .get(module)
            .into_iter()
            .flat_map(|m| &m.names.imports)
            .collect()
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
    fn resolve<T: Eq>(
        &self,
        mut pending: BTreeSet<String>,
        lookup: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        let mut found = None;
        let mut visited = BTreeSet::new();
        while let Some(name) = pending.pop_first() {
            if visited.contains(&name) {
                continue;
            }
            if let Some(target) = lookup(&name) {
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

    fn trait_links(&self, prefix: &str) -> BTreeMap<String, BTreeSet<String>> {
        let mut links = BTreeMap::<String, BTreeSet<String>>::new();
        for (&site, item) in &self.items {
            let Some(ty) = &item.ty else { continue };
            // A blanket impl for T or an impl on an external type has a
            // site but no concrete declaration we can point to here.
            if ty.kind == "impl" && !self.owners.contains_key(site) {
                continue;
            }
            for path in ty.impls.iter().filter_map(|b| b.trait_path.as_deref()) {
                let module = parent(site);
                let candidates = self.candidates(module, path, &self.imports(module));
                let declaration = self.resolve(candidates, |name| {
                    let (&path, item) = self.items.get_key_value(name)?;
                    (item.ty.as_ref()?.kind == "trait").then_some(path)
                });
                if let Some(name) = declaration.and_then(|p| p.strip_prefix(prefix))
                    && let Some(owner) = site.strip_prefix(prefix)
                {
                    links.entry(owner.into()).or_default().insert(name.into());
                }
            }
        }
        links
    }

    fn signature_types(&self, path: &str, module: &str, item: &Item, prefix: &str) -> Vec<Mention> {
        if item.names.mentions.is_empty() {
            return vec![];
        }
        let imports = self.imports(module);
        let declaration = |name: &str| {
            let (&path, it) = self.items.get_key_value(name)?;
            (it.ty.as_ref()?.kind != "impl" && self.items.get(parent(path))?.is_module())
                .then_some(path)
        };
        item.names
            .mentions
            .iter()
            .filter_map(|m| {
                let found = if m.path == "Self" {
                    let owner = parent(path);
                    // In a trait declaration Self stands for an unknown implementor.
                    let target = self.owners.get(owner).map_or(owner, String::as_str);
                    if self.items.get(target)?.ty.as_ref()?.kind == "trait" {
                        return None;
                    }
                    declaration(target)
                } else {
                    self.resolve(self.candidates(module, &m.path, &imports), declaration)
                }?;
                Some(Mention {
                    path: found.strip_prefix(prefix)?.into(),
                    ..m.clone()
                })
            })
            .collect()
    }

    fn outgoing(&self, path: &str, caller: &Item) -> Vec<usize> {
        let module = self.module(path);
        let imports = self.imports(module);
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
                self.resolve(self.candidates(module, &call.path, visible), |name| {
                    self.functions.get(name).copied()
                })
                .flatten()
            })
            .collect()
    }
}

impl<'a> Graph<'a> {
    pub fn contains(&self, path: &str) -> bool {
        self.scope.is_empty() || inside(path, &self.scope)
    }

    pub fn root_file(&self, scope: &str) -> Option<&str> {
        self.symbols.cargo.get(scope)?.names.root_file.as_deref()
    }

    /// The written declaration, even for an impl in another module.
    /// An impl for an external or ambiguous type has no known visibility.
    pub fn type_declaration(&self, path: &str) -> Option<&TypeInfo> {
        let name = self.symbols.impls.get(path).map_or(path, String::as_str);
        self.symbols.types.get(name).copied()
    }

    pub(super) fn cargo_kind(&self, path: &str) -> Option<&'static str> {
        let item = self.symbols.cargo.get(path)?;
        Some(if item.names.root_file.is_some() {
            "crate"
        } else {
            "package"
        })
    }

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
            symbols: Rc::clone(&self.symbols),
        }
    }

    /// Choose a whole project, a subtree, or a function and its direct neighbours.
    pub fn new(root: &'a Item, selected: &str, neighbours: bool) -> Self {
        let paths = root.paths();
        let mut nodes: Vec<_> = paths
            .iter()
            .filter(|(_, item)| {
                item.is_function()
                    || (item.is_module()
                        && !item.children.iter().any(|c| {
                            c.is_module()
                                || c.is_function()
                                || c.children.iter().any(Item::is_function)
                        }))
            })
            .collect();
        // Direct members first, then each nested group as one continuous sector.
        nodes.sort_by(|a, b| parent(&a.0).split("::").cmp(parent(&b.0).split("::")));
        let index = Index::build(&paths, &nodes);
        // A focused type includes impls resolved to it in other modules.
        // A module map still shows those methods where they were written.
        let members: Vec<_> = nodes
            .iter()
            .map(|(path, _)| {
                inside(path, selected)
                    || neighbours
                        && index
                            .owners
                            .get(parent(path))
                            .is_some_and(|ty| ty == selected)
            })
            .collect();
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
        let mut types = BTreeMap::new();
        let mut declarations = BTreeMap::<_, Vec<_>>::new();
        for (path, item) in &paths {
            if let Some(ty) = &item.ty
                && ty.kind != "impl"
                && index.items.get(parent(path)).is_some_and(|p| p.is_module())
                && let Some(name) = path.strip_prefix(&prefix)
            {
                types.insert(name.to_owned(), ty);
                if inside(path, selected) && !item.children.iter().any(Item::is_function) {
                    declarations
                        .entry(parent(name).to_owned())
                        .or_default()
                        .push(name.to_owned());
                }
            }
        }
        let mut cargo = BTreeMap::new();
        for &full in &index.crates {
            let path = full.strip_prefix(&prefix).unwrap_or("");
            if let Some((package, _)) = path.rsplit_once("::") {
                cargo.insert(package.to_owned(), index.items[parent(full)]);
            }
            cargo.insert(path.to_owned(), index.items[full]);
        }
        let mut mentions = Vec::new();
        let nodes = (0..nodes.len())
            .filter(|&i| keep[i])
            .enumerate()
            .map(|(new, old)| {
                remap[old] = Some(new);
                let (path, item) = nodes[old];
                let module = if item.is_module() {
                    path
                } else {
                    index.module(path)
                };
                let uses = index.signature_types(path, module, item, &prefix);
                mentions.extend(uses.into_iter().map(|m| (new, m)));
                Node {
                    id: new,
                    path: path.strip_prefix(&prefix).unwrap_or(path).into(),
                    module: module.strip_prefix(&prefix).unwrap_or("").into(),
                    owner: index
                        .items
                        .get(parent(path))
                        .copied()
                        .filter(|i| i.ty.is_some()),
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
        let traits = index.trait_links(&prefix);
        let impls = index
            .owners
            .into_iter()
            .filter_map(|(site, ty)| {
                Some((
                    site.strip_prefix(&prefix)?.to_owned(),
                    ty.strip_prefix(&prefix)?.to_owned(),
                ))
            })
            .collect();
        Self {
            symbols: Rc::new(Symbols {
                cargo,
                types,
                declarations,
                impls,
                traits,
                mentions,
            }),
            scope,
            nodes,
            edges,
        }
    }
}
