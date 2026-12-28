//! Collect the spellings that can identify a call without type checking.
//! Keep qualified paths even when the glyph band uses only the last name.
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
    pub signature: Option<String>,
    pub unrestricted: bool,
    pub crate_root: bool,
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

// Stop at the function's own body or semicolon. Braces in const generics
// and semicolons inside array types are part of the signature.
fn signature(function: &ast::Fn) -> String {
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
                }
            } else if space {
                text.push(' ');
            }
            space = false;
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
        let mut names = Self {
            signature: Some(signature(function)),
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
