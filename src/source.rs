//! Cargo locates the crate roots. From there follow the written module tree,
//! including inline modules and literal #[path] attributes.
mod atlas;
mod calls;
mod filter;
mod graph;
mod marks;

use std::{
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
pub use graph::{Edge, Graph};
pub use marks::{Mark, Role};

#[derive(Debug)]
pub struct TypeInfo {
    pub kind: &'static str,
    pub impls: Vec<String>,
}

#[derive(Debug)]
pub struct Item {
    pub name: String,
    pub role: Role,
    pub marks: Vec<Mark>,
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
            role: Role::Module,
            marks: Vec::new(),
            children,
            ty: None,
            impl_index: None,
            tokens: [0; 32],
            names: calls::Names::default(),
        }
    }

    pub fn weight(&self) -> usize {
        1 + self.marks.len() + self.children.iter().map(Item::weight).sum::<usize>()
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

    /// A module root is the context for a drawing. A standalone type,
    /// however, is part of the name of every one of its methods.
    pub fn root_prefix(&self) -> String {
        if self.role == Role::Module {
            format!("{}::", self.name)
        } else {
            String::new()
        }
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
            for child in &item.children {
                visit(child, format!("{path}::{}", child.name), out);
            }
            out.push((path, item));
        }
        let mut result = Vec::new();
        visit(self, self.name.clone(), &mut result);
        result.sort_by(|a, b| a.0.cmp(&b.0));
        // Distinct trait implementations or cfg alternatives can have
        // identical paths. Retain the declaration order as a tie-breaker.
        for group in result.chunk_by_mut(|a, b| a.0 == b.0) {
            if group.len() > 1 {
                for (i, (path, _)) in group.iter_mut().enumerate() {
                    path.push_str(&format!("@{}", i + 1));
                }
            }
        }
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
    let mut root = Reader::new(Edition::CURRENT, tests)
        .file(file, name.into_owned(), true)?
        .filter(|root| !root.children.is_empty())
        .with_context(|| {
            format!(
                "no named Rust items in {}{}",
                file.display(),
                test_hint(tests)
            )
        })?;
    // A file containing just an algorithm should be a portrait of that algorithm.
    if root.children.len() == 1 && root.children[0].role != Role::Module {
        return Ok(root.children.remove(0));
    }
    root.names.crate_root = true;
    Ok(root)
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
    let mut roots = packages
        .into_iter()
        .filter_map(|pkg| read_package(pkg, tests).transpose())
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

fn read_package(pkg: &Package, tests: bool) -> Result<Option<Item>> {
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
        let used = |name: &str| targets.iter().any(|target| target.name == name);
        let mut base = t.name.replace('-', "_");
        if t.is_test() {
            base.push_str("_test");
        } else if t.is_bin() && used(&base) {
            base.push_str("_bin");
        }
        let mut name = base.clone();
        let mut suffix = 1;
        while used(&name) {
            suffix += 1;
            name = format!("{base}_{suffix}");
        }
        let mut reader = Reader::new(t.edition.as_str().parse()?, tests);
        if let Some(mut target) = reader.file(t.src_path.as_std_path(), name, true)? {
            target.names.crate_root = true;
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

    fn file(&mut self, file: &Path, name: String, root: bool) -> Result<Option<Item>> {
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
        let dir = if root || file.ends_with("mod.rs") {
            parent.to_owned()
        } else {
            file.with_extension("")
        };
        self.stack.push(absolute);
        let items = self.items(&syntax, &dir, parent)?;
        self.stack.pop();
        let mut module = Item::module(name, items);
        module.names = calls::Names::module(&syntax);
        Ok(Some(module))
    }

    fn items(&mut self, scope: &SyntaxNode, dir: &Path, attr_dir: &Path) -> Result<Vec<Item>> {
        let mut items = Vec::new();
        let mut impls = Vec::new();
        for item in scope.children().filter_map(ast::Item::cast) {
            use ast::Item::*;
            let role = match &item {
                Module(m) => {
                    items.extend(self.module(m, dir, attr_dir)?);
                    continue;
                }
                Impl(block) => {
                    if let Some(list) = block.assoc_item_list() {
                        let ty = block.self_ty().context("missing impl type")?;
                        let owner = calls::type_path(ty).unwrap_or_else(|| "impl".into());
                        let header = match block.trait_().and_then(calls::type_path) {
                            Some(tr) => format!("impl {tr} for {owner}"),
                            None => format!("impl {owner}"),
                        };
                        impls.push((owner, header, self.items(list.syntax(), dir, attr_dir)?));
                    }
                    continue;
                }
                Fn(_) | MacroDef(_) | MacroRules(_) => Role::Function,
                Enum(_) | Struct(_) | Trait(_) | Union(_) | TypeAlias(_) => Role::Type,
                Const(_) | Static(_) => Role::Local,
                _ => continue,
            };
            let Some(name) = item.syntax().children().find_map(ast::Name::cast) else {
                continue;
            };
            let name = name.text().to_string();
            let ty = (role == Role::Type).then(|| TypeInfo {
                kind: match &item {
                    Struct(_) => "struct",
                    Enum(_) => "enum",
                    Trait(_) => "trait",
                    Union(_) => "union",
                    _ => "type",
                },
                impls: Vec::new(),
            });
            let mut child = Item {
                name,
                role,
                ty,
                impl_index: None,
                children: Vec::new(),
                tokens: token_bands(item.syntax()),
                marks: Vec::new(),
                names: match &item {
                    Fn(f) => calls::Names::function(f),
                    _ => calls::Names::default(),
                },
            };
            if let Trait(t) = &item
                && let Some(list) = t.assoc_item_list()
            {
                child.children = self.items(list.syntax(), dir, attr_dir)?;
            } else {
                child.marks = marks::trace(item.syntax(), &child.name);
            }
            items.push(child);
        }
        // An impl may be written before its type, or in a different module.
        for (path, header, mut methods) in impls {
            let name = path.rsplit("::").next().unwrap().to_owned();
            let owner = if let Some(owner) = items
                .iter_mut()
                .find(|i| i.name == name && i.role == Role::Type)
            {
                owner
            } else {
                items.push(Item {
                    name,
                    role: Role::Type,
                    ty: Some(TypeInfo {
                        kind: "impl",
                        impls: Vec::new(),
                    }),
                    impl_index: None,
                    children: Vec::new(),
                    tokens: [0; 32],
                    names: calls::Names {
                        implementation: Some(path),
                        ..Default::default()
                    },
                    marks: Vec::new(),
                });
                items.last_mut().unwrap()
            };
            let ty = owner.ty.as_mut().unwrap();
            for method in &mut methods {
                method.impl_index = Some(ty.impls.len());
            }
            ty.impls.push(header);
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
        eprintln!(
            "warning: could not locate module '{name}' in {}",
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
