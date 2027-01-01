//! Collect the spellings that can identify a call without type checking.
use std::{collections::BTreeMap, rc::Rc};

use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, WalkEvent,
    ast::{self, HasLoopBody, HasName, HasVisibility},
    match_ast,
};

#[derive(Default, Debug)]
pub(super) struct Names {
    pub imports: Vec<Import>,
    pub calls: Vec<Call>,
    pub flow: super::Flow,
    pub signature: Option<String>,
    pub mentions: Vec<Mention>,
    pub unrestricted: bool,
    /// Basename of the standalone source or Cargo target's entry point.
    pub root_file: Option<String>,
    pub implementation: Option<String>,
}

#[derive(Debug)]
pub(super) struct Call {
    pub path: String,
    // Most functions have no local imports. All calls in one lexical
    // scope can share a snapshot, even when a nested block shadows a name.
    pub imports: Rc<Vec<Import>>,
}

#[derive(Debug, Clone)]
pub(super) struct Import {
    /// None denotes a glob.
    pub alias: Option<String>,
    pub path: String,
}

impl Import {
    pub fn shadowed_by(&self, inner: &[Import]) -> bool {
        self.alias.is_some() && inner.iter().any(|i| i.alias == self.alias)
    }
}

fn path(p: ast::Path) -> Option<String> {
    let parts = p
        .segments()
        .map(|segment| Some(segment.name_ref()?.text().to_string()))
        .collect::<Option<Vec<_>>>()?;
    Some(parts.join("::"))
}

// Preserve the written scope without exposing comments inside it.
pub(super) fn visibility(item: &ast::Item) -> Option<String> {
    let vis = item.syntax().children().find_map(ast::Visibility::cast)?;
    let Some(inner) = vis.visibility_inner() else {
        return Some("pub".into());
    };
    let prefix = if inner.in_token().is_some() {
        "in "
    } else {
        ""
    };
    Some(format!("pub({prefix}{})", path(inner.path()?)?))
}

fn import(tree: ast::UseTree, prefix: &str, out: &mut Vec<Import>) {
    let mut full = prefix.to_owned();
    if let Some(part) = tree.path().and_then(path)
        && (part != "self" || prefix.is_empty())
    {
        if !full.is_empty() {
            full.push_str("::");
        }
        full.push_str(&part);
    }
    if let Some(list) = tree.use_tree_list() {
        for child in list.use_trees() {
            import(child, &full, out);
        }
        return;
    }
    let alias = if tree.star_token().is_some() {
        None
    } else if let Some(rename) = tree.rename() {
        let Some(name) = rename.name() else { return };
        Some(name.text().to_string())
    } else {
        Some(full.rsplit("::").next().unwrap_or_default().to_owned())
    };
    out.push(Import { alias, path: full });
}

pub(super) fn type_path(ty: ast::Type) -> Option<String> {
    match ty {
        ast::Type::RefType(reference) => type_path(reference.ty()?),
        ast::Type::PathType(ty) => path(ty.path()?),
        _ => None,
    }
}

fn expr_path(expr: ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(expr) = expr else {
        return None;
    };
    path(expr.path()?)
}

fn constructor(expr: ast::Expr) -> Option<String> {
    match expr {
        ast::Expr::RecordExpr(record) => path(record.path()?),
        ast::Expr::CallExpr(call) => {
            let name = expr_path(call.expr()?)?;
            let (ty, method) = name.rsplit_once("::")?;
            matches!(method, "new" | "default").then(|| ty.to_owned())
        }
        _ => None,
    }
}

type Bindings = BTreeMap<String, Option<String>>;

fn bind(locals: &mut Bindings, pat: Option<ast::Pat>, mut ty: Option<String>) {
    let Some(pat) = pat else { return };
    for ident in pat.syntax().descendants().filter_map(ast::IdentPat::cast) {
        if let Some(name) = ident.name() {
            // The type of a whole tuple is not the type of each binding.
            let binding = if ident.syntax() == pat.syntax() {
                ty.take()
            } else {
                None
            };
            locals.insert(name.text().to_string(), binding);
        }
    }
}

fn method(call: ast::MethodCallExpr, locals: &Bindings) -> Option<String> {
    let receiver = expr_path(call.receiver()?)?;
    let owner = if receiver == "self" {
        "Self"
    } else {
        locals.get(&receiver)?.as_deref()?
    };
    Some(format!("{owner}::{}", call.name_ref()?.text()))
}

fn enter_block(block: &ast::BlockExpr, locals: &mut Bindings, imports: &mut Rc<Vec<Import>>) {
    // Item names apply throughout the enclosing block, including statements
    // written before a use declaration or a block-local function.
    if let Some(list) = block.stmt_list() {
        let inner = Names::module(list.syntax()).imports;
        if !inner.is_empty() {
            let visible = Rc::make_mut(imports);
            visible.retain(|i| !i.shadowed_by(&inner));
            visible.extend(inner);
        }
        for name in list
            .syntax()
            .children()
            .filter_map(ast::Fn::cast)
            .filter_map(|f| f.name())
        {
            locals.insert(name.text().to_string(), None);
        }
    }
    // A binding from a loop or a conditional pattern is visible in the
    // body, but not in the iterable, scrutinee or else branch.
    if let Some(parent) = block.syntax().parent() {
        let body = Some(block);
        let condition = match_ast! {
            match parent {
                ast::ForExpr(expr) => {
                    if expr.loop_body().as_ref() == body {
                        bind(locals, expr.pat(), None);
                    }
                    None
                },
                ast::IfExpr(expr) => expr.condition().filter(|_| expr.then_branch().as_ref() == body),
                ast::WhileExpr(expr) => expr.condition().filter(|_| expr.loop_body().as_ref() == body),
                _ => None
            }
        };
        if let Some(ast::Expr::LetExpr(expr)) = condition {
            bind(locals, expr.pat(), None);
        }
    }
}

/// The written type name in a parameter or result, excluding implicit receivers.
#[derive(Debug, Clone)]
pub struct Mention {
    pub path: String,
    pub start: usize,
    pub end: usize,
    pub output: bool,
}

fn signature_paths(function: &ast::Fn) -> BTreeMap<ra_ap_syntax::TextSize, (String, bool)> {
    let mut names = BTreeMap::new();
    // A method or its enclosing trait or impl may shadow a name in this module.
    let generics: Vec<_> = function
        .syntax()
        .ancestors()
        .filter_map(|scope| scope.children().find_map(ast::GenericParamList::cast))
        .flat_map(|list| list.syntax().children().filter_map(ast::TypeParam::cast))
        .filter_map(|p| p.name().map(|n| n.text().to_string()))
        .collect();
    let inputs = function
        .param_list()
        .into_iter()
        .flat_map(|list| {
            // A typed receiver such as self: Box<Self> spells out a type.
            // An ordinary &self has no type name to link.
            let receiver = list.self_param().and_then(|p| p.ty());
            receiver
                .into_iter()
                .chain(list.params().filter_map(|p| p.ty()))
        })
        .map(|ty| (ty, false));
    let result = function
        .ret_type()
        .and_then(|r| r.ty())
        .map(|ty| (ty, true));
    for (ty, output) in inputs.chain(result) {
        // Keep the actual type names in e.g. &[Command] and Result<(), Cell>.
        // Compile-time expressions and attribute arguments are not type uses.
        let mut walk = ty.syntax().preorder();
        while let Some(event) = walk.next() {
            let WalkEvent::Enter(node) = event else {
                continue;
            };
            if ast::Expr::can_cast(node.kind()) || ast::AnyAttr::can_cast(node.kind()) {
                walk.skip_subtree();
                continue;
            }
            let Some(p) = ast::PathType::cast(node).and_then(|t| t.path()) else {
                continue;
            };
            let Some(last) = p.segment().and_then(|s| s.name_ref()) else {
                continue;
            };
            let Some(spelling) = path(p) else { continue };
            let head = spelling.split("::").next().unwrap_or_default();
            if !generics.iter().any(|g| g == head) {
                names.insert(last.syntax().text_range().start(), (spelling, output));
            }
        }
    }
    names
}

// Stop at the function's own body or semicolon. Braces in const generics
// and semicolons inside array types are part of the signature.
fn signature(function: &ast::Fn, mentions: &mut Vec<Mention>) -> String {
    let mut names = signature_paths(function);
    // JavaScript string offsets count UTF-16 units in the displayed signature.
    let mut units = 0;
    let mut text = String::new();
    let mut space = false;
    let mut walk = function.syntax().preorder_with_tokens();
    while let Some(event) = walk.next() {
        let WalkEvent::Enter(element) = event else {
            continue;
        };
        if matches!(
            element.kind(),
            SyntaxKind::BLOCK_EXPR | SyntaxKind::SEMICOLON
        ) && element.parent().as_ref() == Some(function.syntax())
        {
            break;
        }
        if ast::AnyAttr::can_cast(element.kind()) {
            walk.skip_subtree();
        } else if let Some(token) = element.into_token() {
            if token.kind().is_trivia() {
                space = !text.is_empty() && !text.ends_with('(');
                continue;
            }
            if token.kind() == SyntaxKind::R_PAREN
                && token
                    .parent()
                    .is_some_and(|p| ast::ParamList::can_cast(p.kind()))
            {
                if text.ends_with(',') {
                    text.pop();
                    units -= 1;
                }
            } else if space {
                text.push(' ');
                units += 1;
            }
            space = false;
            let start = units;
            units += token.text().encode_utf16().count();
            if let Some((path, output)) = names.remove(&token.text_range().start()) {
                mentions.push(Mention {
                    path,
                    start,
                    end: units,
                    output,
                });
            }
            text.push_str(token.text());
        }
    }
    text
}

impl Names {
    pub fn module(scope: &SyntaxNode) -> Self {
        let mut names = Self::default();
        for tree in scope
            .children()
            .filter_map(ast::Use::cast)
            .filter_map(|u| u.use_tree())
        {
            import(tree, "", &mut names.imports);
        }
        // A facade can expose a sibling crate as a module, for example
        // `pub extern crate engine as core;`. Follow it like a named use.
        for decl in scope.children().filter_map(ast::ExternCrate::cast) {
            let Some(name) = decl.name_ref() else {
                continue;
            };
            let alias = match decl.rename() {
                Some(rename) => {
                    let Some(alias) = rename.name() else { continue };
                    alias.text().to_string()
                }
                None => name.text().to_string(),
            };
            let path = if name.text() == "self" {
                "crate".into()
            } else {
                name.text().to_string()
            };
            names.imports.push(Import {
                alias: Some(alias),
                path,
            });
        }
        names
    }

    pub fn function(function: &ast::Fn) -> Self {
        let mut mentions = Vec::new();
        let mut names = Self {
            signature: Some(signature(function, &mut mentions)),
            mentions,
            unrestricted: matches!(
                function.visibility().map(|v| v.kind()),
                Some(ast::VisibilityKind::Pub)
            ),
            ..Self::default()
        };
        let mut locals = Bindings::new();
        if let Some(params) = function.param_list() {
            for param in params.params() {
                bind(&mut locals, param.pat(), param.ty().and_then(type_path));
            }
        }
        let Some(body) = function.body() else {
            return names;
        };
        let mut imports = Rc::new(Vec::<Import>::new());
        let mut scopes = Vec::new();
        let mut walk = body.syntax().preorder();
        while let Some(event) = walk.next() {
            let node = match event {
                WalkEvent::Leave(node) => {
                    // Bind *after* the initializer, so let n = n() still
                    // records the call. Restore shadowed locals at block exit.
                    if let Some(stmt) = ast::LetStmt::cast(node.clone()) {
                        let ty = stmt
                            .ty()
                            .and_then(type_path)
                            .or_else(|| stmt.initializer().and_then(constructor));
                        bind(&mut locals, stmt.pat(), ty);
                    } else if ast::BlockExpr::can_cast(node.kind())
                        || ast::ClosureExpr::can_cast(node.kind())
                        || ast::MatchArm::can_cast(node.kind())
                    {
                        (locals, imports) = scopes.pop().expect("unbalanced block");
                    }
                    continue;
                }
                WalkEvent::Enter(node) => node,
            };
            // The weave counts written calls, including ones we cannot resolve.
            use SyntaxKind::*;
            match node.kind() {
                CALL_EXPR | METHOD_CALL_EXPR | MACRO_CALL => names.flow.calls += 1,
                WHILE_EXPR | LOOP_EXPR | FOR_EXPR => names.flow.loops += 1,
                IF_EXPR | MATCH_EXPR | MATCH_ARM => names.flow.branches += 1,
                _ => {}
            }
            match_ast! {
                match node {
                    ast::BlockExpr(block) => {
                        scopes.push((locals.clone(), Rc::clone(&imports)));
                        enter_block(&block, &mut locals, &mut imports);
                    },
                    ast::MatchArm(arm) => {
                        scopes.push((locals.clone(), Rc::clone(&imports)));
                        bind(&mut locals, arm.pat(), None);
                    },
                    ast::ClosureExpr(expr) => {
                        scopes.push((locals.clone(), Rc::clone(&imports)));
                        if let Some(params) = expr.param_list() {
                            for param in params.params() {
                                bind(&mut locals, param.pat(), param.ty().and_then(type_path));
                            }
                        }
                    },
                    ast::Fn(_) => walk.skip_subtree(),
                    ast::CallExpr(call) => if let Some(path) = call.expr().and_then(expr_path)
                        && !locals.contains_key(&path)
                    {
                        names.calls.push(Call {path, imports: Rc::clone(&imports)});
                    },
                    ast::MethodCallExpr(call) => if let Some(path) = method(call, &locals) {
                        names.calls.push(Call {path, imports: Rc::clone(&imports)});
                    },
                    _ => {}
                }
            }
        }
        names
    }
}
