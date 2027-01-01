//! Cargo locates the crate roots. From there follow the written module tree,
//! including inline modules and literal #[path] attributes.
mod atlas;
mod calls;
mod filter;
mod graph;

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail, ensure};
use cargo_metadata::{MetadataCommand, Package};
use ra_ap_syntax::{
    AstNode, AstToken, Edition, SourceFile, SyntaxKind, SyntaxNode,
    ast::{self, HasAttrs, HasName},
};

pub use atlas::{Atlas, Group};
pub use graph::{Edge, Graph, Node};

/// Counts for the decorative weave, collected while reading each function.
#[derive(Debug, Default)]
pub struct Flow {
    pub loops: u32,
    pub calls: u32,
    pub branches: u32,
}

#[derive(Debug)]
pub struct TypeInfo {
    pub kind: &'static str,
    pub visibility: Option<String>,
    pub impls: Vec<ImplBlock>,
}

#[derive(Debug)]
pub struct ImplBlock {
    pub header: String,
    /// Only positive trait impls establish a relationship on the map.
    trait_path: Option<String>,
}

impl TypeInfo {
    pub fn declared_pub(&self) -> bool {
        self.visibility.as_deref() == Some("pub")
    }
}

/// Modules contain functions and types. Only functions carry a signature.
#[derive(Debug)]
pub struct Item {
    pub name: String,
    pub children: Vec<Item>,
    pub ty: Option<TypeInfo>,
    /// Index into the parent's written impl blocks, in source order.
    pub impl_index: Option<usize>,
    tokens: [u32; 32],
    names: calls::Names,
}

impl Item {
    fn module(name: String, children: Vec<Item>) -> Self {
        Self {
            name,
            children,
            ty: None,
            impl_index: None,
            tokens: [0; 32],
            names: calls::Names::default(),
        }
    }

    pub fn weight(&self) -> usize {
        let flow = self.flow();
        1 + (flow.calls + flow.loops + flow.branches) as usize
            + self.children.iter().map(Item::weight).sum::<usize>()
    }

    pub fn flow(&self) -> &Flow {
        &self.names.flow
    }

    pub fn is_module(&self) -> bool {
        self.ty.is_none() && !self.is_function()
    }

    pub fn is_function(&self) -> bool {
        self.signature().is_some()
    }

    pub fn signature(&self) -> Option<&str> {
        self.names.signature.as_deref()
    }

    /// Only the written `pub`. Enclosing modules and re-exports can affect reachability.
    pub fn declared_pub(&self) -> bool {
        self.names.unrestricted
    }

    pub fn root_prefix(&self) -> String {
        format!("{}::", self.name)
    }

    /// Local columns of token detail. A spelling change affects its own
    /// column in the sky around the chart.
    pub fn bands(&self) -> [u32; 32] {
        Self::combine_bands(self.tokens, self.children.iter())
    }

    fn combine_bands<'a>(
        mut result: [u32; 32],
        items: impl Iterator<Item = &'a Item>,
    ) -> [u32; 32] {
        for (i, child) in items.enumerate() {
            for (j, value) in child.bands().into_iter().enumerate() {
                let k = (i + j) % result.len();
                result[k] = result[k].rotate_left(5) ^ value;
            }
        }
        result
    }

    pub fn paths(&self) -> Vec<(String, &Item)> {
        fn visit<'a>(item: &'a Item, path: String, out: &mut Vec<(String, &'a Item)>) {
            out.push((path.clone(), item));
            let mut children: Vec<_> = item.children.iter().collect();
            children.sort_by_key(|c| &c.name);
            // Number siblings before descending so a cfg alternative keeps
            // its own methods. A module and a function can share a spelling:
            // only the module can be a prefix in search::PatternMatcher.
            for group in children.chunk_by(|a, b| a.name == b.name) {
                let scopes = group.iter().filter(|c| !c.is_function()).count();
                for (i, child) in group.iter().enumerate() {
                    let mut name = format!("{path}::{}", child.name);
                    if group.len() > 1 && (child.is_function() || scopes > 1) {
                        name.push_str(&format!("@{}", i + 1));
                    }
                    visit(child, name, out);
                }
            }
        }
        let mut result = Vec::new();
        visit(self, self.name.clone(), &mut result);
        result
    }

    /// Return the canonical path as well as the item, even for a suffix query.
    pub fn select(&self, query: &str) -> Result<(String, &Item)> {
        let suffix = format!("::{query}");
        let paths = self.paths();
        if let Some(found) = paths.iter().find(|(path, _)| path == query) {
            return Ok(found.clone());
        }
        let matches: Vec<_> = paths
            .iter()
            .filter(|(path, _)| {
                path.ends_with(&suffix)
                    || path.rsplit_once('@').is_some_and(|(base, index)| {
                        index.parse::<usize>().is_ok() && (base == query || base.ends_with(&suffix))
                    })
            })
            .collect();
        match &matches[..] {
            [] => bail!("no item named '{query}'. Use --list to see available paths"),
            [found] => Ok((*found).clone()),
            _ => {
                let names: Vec<_> = matches
                    .iter()
                    .take(8)
                    .map(|(path, _)| path.as_str())
                    .collect();
                bail!(
                    "ambiguous item '{query}'. Matches include {}",
                    names.join(", ")
                )
            }
        }
    }
}

fn test_hint(tests: bool) -> &'static str {
    if tests {
        ""
    } else {
        ". Pass --tests to include test code"
    }
}

pub fn standalone(file: &Path, tests: bool) -> Result<Item> {
    let name = file
        .file_stem()
        .context("expected a Rust file")?
        .to_string_lossy();
    Reader::new(Edition::CURRENT, tests)
        .file(file, name.into_owned(), true)?
        .filter(|root| !root.children.is_empty())
        .with_context(|| {
            format!(
                "no modules, types or functions in {}{}",
                file.display(),
                test_hint(tests)
            )
        })
}

pub fn cargo(
    manifest: Option<&Path>,
    package: Option<&str>,
    workspace: bool,
    tests: bool,
) -> Result<Item> {
    let mut cmd = MetadataCommand::new();
    if let Some(path) = manifest {
        cmd.manifest_path(path);
    }
    let meta = cmd
        .no_deps()
        .exec()
        .context("could not discover Cargo targets")?;
    let mut packages = if let Some(name) = package {
        let package = meta
            .workspace_packages()
            .into_iter()
            .find(|p| p.name.as_str() == name)
            .with_context(|| format!("package '{name}' is not in this workspace"))?;
        vec![package]
    } else if workspace {
        meta.workspace_packages()
    } else {
        meta.workspace_default_packages()
    };
    packages.sort_by_key(|p| &p.name);
    ensure!(!packages.is_empty(), "no packages to render");
    // A binary in another package can have the library's name. Numbering
    // both like duplicate Rust items would break imports of the library.
    let libraries: BTreeSet<_> = packages
        .iter()
        .flat_map(|pkg| &pkg.targets)
        .filter(|t| t.is_lib() || t.is_rlib() || t.is_dylib() || t.is_proc_macro())
        .map(|t| t.name.as_str())
        .collect();
    let mut roots = packages
        .into_iter()
        .filter_map(|pkg| read_package(pkg, tests, &libraries).transpose())
        .collect::<Result<Vec<_>>>()?;
    ensure!(
        !roots.is_empty(),
        "no Cargo targets to draw{}",
        test_hint(tests)
    );
    if roots.len() == 1 {
        return Ok(roots.remove(0));
    }
    // A virtual workspace has no package of its own. Use its directory
    // even when invoked inside a member or with an absolute manifest path.
    let name = meta
        .packages
        .iter()
        .find(|p| p.manifest_path.parent() == Some(meta.workspace_root.as_path()))
        .map(|p| p.name.as_str())
        .or_else(|| meta.workspace_root.file_name())
        .filter(|name| !name.contains("::") && !name.chars().any(char::is_control))
        .unwrap_or("workspace");
    Ok(Item::module(name.into(), roots))
}

fn read_package(pkg: &Package, tests: bool, libraries: &BTreeSet<&str>) -> Result<Option<Item>> {
    let mut targets: Vec<Item> = Vec::new();
    let mut included: Vec<_> = pkg
        .targets
        .iter()
        .filter(|t| !(t.is_example() || t.is_bench() || t.is_custom_build()))
        .filter(|t| tests || !t.is_test())
        .collect();
    // Reserve the library's import name first. Adding integration tests
    // must never rename a library or binary that a call already points to.
    included.sort_by_key(|t| (t.is_test(), t.is_bin()));
    for t in included {
        let used = |name: &str| {
            targets.iter().any(|target| target.name == name)
                || (t.is_bin() || t.is_test()) && libraries.contains(name)
        };
        let mut base = t.name.replace('-', "_");
        if t.is_test() {
            base.push_str("_test");
        } else if t.is_bin() && used(&base) {
            // Prefer the package name for a standalone CLI. A binary
            // beside its own library keeps the familiar _bin suffix.
            if targets.is_empty() {
                base = pkg.name.replace('-', "_");
            }
            if used(&base) {
                base.push_str("_bin");
            }
        }
        let mut name = base.clone();
        let mut suffix = 1;
        while used(&name) {
            suffix += 1;
            name = format!("{base}_{suffix}");
        }
        let mut reader = Reader::new(t.edition.as_str().parse()?, tests);
        if let Some(target) = reader.file(t.src_path.as_std_path(), name, true)? {
            targets.push(target);
        }
    }
    Ok(match targets.len() {
        0 | 1 => targets.pop(),
        _ => Some(Item::module(pkg.name.replace('-', "_"), targets)),
    })
}

struct Reader {
    edition: Edition,
    tests: bool,
    stack: Vec<PathBuf>,
}

impl Reader {
    fn new(edition: Edition, tests: bool) -> Self {
        Self {
            edition,
            tests,
            stack: Vec::new(),
        }
    }

    fn file(&mut self, file: &Path, name: String, use_parent: bool) -> Result<Option<Item>> {
        let absolute = file
            .canonicalize()
            .with_context(|| format!("cannot open {}", file.display()))?;
        ensure!(absolute.is_file(), "{} is not a file", file.display());
        ensure!(
            !self.stack.contains(&absolute),
            "cyclic module at {}",
            file.display()
        );
        let source =
            fs::read_to_string(file).with_context(|| format!("cannot read {}", file.display()))?;
        let parsed = SourceFile::parse(&source, self.edition);
        if let Some(err) = parsed.errors().first() {
            let offset = usize::from(err.range().start());
            let line = source[..offset].bytes().filter(|&b| b == b'\n').count() + 1;
            bail!("{}:{line}: {err}", file.display());
        }
        let mut syntax = parsed.tree().syntax().clone();
        if !self.tests {
            let Some(filtered) = filter::without_tests(syntax) else {
                return Ok(None);
            };
            syntax = filtered;
        }
        let parent = file.parent().context("missing parent directory")?;
        let dir = if use_parent || file.ends_with("mod.rs") {
            parent.to_owned()
        } else {
            file.with_extension("")
        };
        self.stack.push(absolute);
        let items = self.items(&syntax, &dir, parent)?;
        self.stack.pop();
        let mut module = Item::module(name, items);
        module.names = calls::Names::module(&syntax);
        // A #[path] module also uses its parent directory, but only the
        // outermost file is a crate root. Keep directory names off the map.
        if self.stack.is_empty() {
            let filename = file.file_name().context("expected a source filename")?;
            module.names.root_file = Some(filename.to_string_lossy().into_owned());
        }
        Ok(Some(module))
    }

    fn items(&mut self, scope: &SyntaxNode, dir: &Path, attr_dir: &Path) -> Result<Vec<Item>> {
        let mut items = Vec::new();
        let mut impls = Vec::new();
        for item in scope.children().filter_map(ast::Item::cast) {
            use ast::Item::*;
            let kind = match &item {
                Module(m) => {
                    items.extend(self.module(m, dir, attr_dir)?);
                    continue;
                }
                Impl(block) => {
                    if let Some(list) = block.assoc_item_list() {
                        let ty = block.self_ty().context("missing impl type")?;
                        let owner = calls::type_path(ty).unwrap_or_else(|| "impl".into());
                        let trait_path = block.trait_().and_then(calls::type_path);
                        let negative = block.excl_token().is_some();
                        let header = match &trait_path {
                            Some(tr) if negative => format!("impl !{tr} for {owner}"),
                            Some(tr) => format!("impl {tr} for {owner}"),
                            None => format!("impl {owner}"),
                        };
                        let info = ImplBlock {
                            header,
                            trait_path: trait_path.filter(|_| !negative),
                        };
                        impls.push((owner, info, self.items(list.syntax(), dir, attr_dir)?));
                    }
                    continue;
                }
                Fn(_) => None,
                Struct(_) => Some("struct"),
                Enum(_) => Some("enum"),
                Trait(_) => Some("trait"),
                Union(_) => Some("union"),
                TypeAlias(_) => Some("type"),
                _ => continue,
            };
            let Some(name) = item.syntax().children().find_map(ast::Name::cast) else {
                continue;
            };
            let name = name.text().to_string();
            let ty = kind.map(|kind| TypeInfo {
                kind,
                visibility: calls::visibility(&item),
                impls: Vec::new(),
            });
            let mut child = Item {
                name,
                ty,
                impl_index: None,
                children: Vec::new(),
                tokens: token_bands(item.syntax()),
                names: match &item {
                    Fn(f) => calls::Names::function(f),
                    _ => calls::Names::default(),
                },
            };
            if let Trait(t) = &item
                && let Some(list) = t.assoc_item_list()
            {
                child.children = self.items(list.syntax(), dir, attr_dir)?;
            }
            items.push(child);
        }
        // An impl may be written before its type, or in a different module.
        for (path, block, mut methods) in impls {
            let name = path.rsplit("::").next().unwrap().to_owned();
            let owner =
                if let Some(owner) = items.iter_mut().find(|i| i.name == name && i.ty.is_some()) {
                    owner
                } else {
                    items.push(Item {
                        name,
                        ty: Some(TypeInfo {
                            kind: "impl",
                            visibility: None,
                            impls: Vec::new(),
                        }),
                        impl_index: None,
                        children: Vec::new(),
                        tokens: [0; 32],
                        names: calls::Names {
                            implementation: Some(path),
                            ..Default::default()
                        },
                    });
                    items.last_mut().unwrap()
                };
            let ty = owner.ty.as_mut().unwrap();
            for method in &mut methods {
                method.impl_index = Some(ty.impls.len());
            }
            ty.impls.push(block);
            owner.children.extend(methods);
        }
        Ok(items)
    }

    fn module(&mut self, m: &ast::Module, dir: &Path, attr_dir: &Path) -> Result<Option<Item>> {
        let name = m.name().context("missing module name")?.text().to_string();
        let stem = name.trim_start_matches("r#");
        let path = m.attrs().find_map(|attr| {
            if attr.simple_name()?.as_str() != "path" {
                return None;
            }
            let ast::Meta::KeyValueMeta(meta) = attr.meta()? else {
                return None;
            };
            let ast::Expr::Literal(expr) = meta.expr()? else {
                return None;
            };
            let value = ast::String::cast(expr.token())?.value().ok()?.into_owned();
            Some(attr_dir.join(value))
        });
        if let Some(list) = m.item_list() {
            let subdir = path.unwrap_or_else(|| dir.join(stem));
            let mut module = Item::module(name, self.items(list.syntax(), &subdir, &subdir)?);
            module.names = calls::Names::module(list.syntax());
            return Ok(Some(module));
        }
        if let Some(path) = path {
            return self.file(&path, name, true);
        }
        for candidate in [
            dir.join(format!("{stem}.rs")),
            dir.join(stem).join("mod.rs"),
        ] {
            if candidate.is_file() {
                return self.file(&candidate, name, false);
            }
        }
        // cfg-gated or generated modules need not exist in the checkout.
        use clap_cargo::style::WARN;
        anstream::eprintln!(
            "{WARN}warning:{WARN:#} could not locate module '{name}' in {}",
            dir.display()
        );
        Ok(Some(Item::module(name, Vec::new())))
    }
}

// Distribute tokens round-robin so adding a newline or a trailing comma
// won't move a star. No literal contents are copied into the SVG.
fn token_bands(root: &SyntaxNode) -> [u32; 32] {
    use SyntaxKind::{COMMA, INNER_DOC_COMMENT, OUTER_DOC_COMMENT};
    let tokens = root
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|t| {
            !t.kind().is_trivia()
                && !matches!(t.kind(), COMMA | INNER_DOC_COMMENT | OUTER_DOC_COMMENT)
        });
    let mut bands = [0u32; 32];
    for (index, token) in tokens.enumerate() {
        let slot = &mut bands[index % bands.len()];
        for byte in token.text().bytes() {
            *slot = slot.wrapping_mul(16777619) ^ u32::from(byte);
        }
    }
    bands
}
