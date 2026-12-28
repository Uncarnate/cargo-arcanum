//! Prune test-only syntax once, before following modules, resolving imports
//! or counting calls. A test-only block can live inside a normal function.
use ra_ap_syntax::{
    AstNode, Direction, SyntaxKind, SyntaxNode, WalkEvent, algo, ast, syntax_editor::SyntaxEditor,
};

pub(super) fn without_tests(root: SyntaxNode) -> Option<SyntaxNode> {
    let (editor, root) = SyntaxEditor::new(root);
    let mut walk = root.preorder();
    while let Some(event) = walk.next() {
        let WalkEvent::Enter(node) = event else {
            continue;
        };
        let Some(owner) = ast::AnyHasAttrs::cast(node.clone()) else {
            continue;
        };
        if !ast::attrs_including_inner(&owner)
            .filter_map(|attr| attr.meta())
            .any(|meta| test_only(meta, ast::Fn::can_cast(node.kind())))
        {
            continue;
        }
        if node == root {
            return None;
        }
        // An expression statement owns its semicolon. Leaving one behind
        // would change the stars in the margin when only tests changed.
        let node = node
            .parent()
            .filter(|parent| ast::ExprStmt::can_cast(parent.kind()))
            .unwrap_or(node);
        // Removing a test-only parameter must not leave a hole in a signature.
        if let Some(next) = algo::non_trivia_sibling(node.clone().into(), Direction::Next)
            && next.kind() == SyntaxKind::COMMA
        {
            editor.delete(next);
        }
        editor.delete(node);
        walk.skip_subtree();
    }
    Some(editor.finish().new_root().clone())
}

fn test_only(meta: ast::Meta, function: bool) -> bool {
    match meta {
        // Leave unrelated gates alone, even a permanently disabled cfg(any()).
        ast::Meta::CfgMeta(cfg) => cfg.cfg_predicate().is_some_and(|gate| {
            enabled(gate.clone(), false) == Some(false) && enabled(gate, true) != Some(false)
        }),
        ast::Meta::CfgAttrMeta(cfg) => {
            cfg.cfg_predicate().and_then(|gate| enabled(gate, false)) == Some(true)
                && cfg.metas().any(|meta| test_only(meta, function))
        }
        // Includes qualified attributes such as #[tokio::test].
        _ => {
            function
                && meta
                    .path()
                    .and_then(|p| p.segment()?.name_ref())
                    .is_some_and(|name| name.text() == "test")
        }
    }
}

/// Only the `test` flag is known. Keep alternatives that could be enabled by a
/// feature, platform or other configuration, e.g. any(test, feature = "mock").
fn enabled(predicate: ast::CfgPredicate, test: bool) -> Option<bool> {
    match predicate {
        ast::CfgPredicate::CfgAtom(atom) if atom.true_token().is_some() => Some(true),
        ast::CfgPredicate::CfgAtom(atom) if atom.false_token().is_some() => Some(false),
        ast::CfgPredicate::CfgAtom(atom) => {
            (atom.ident_token()?.text() == "test" && atom.eq_token().is_none()).then_some(test)
        }
        ast::CfgPredicate::CfgComposite(group) => {
            let mut values = group.cfg_predicates().map(|p| enabled(p, test));
            let decisive = match group.keyword()?.text() {
                "not" => return values.next()?.map(|value| !value),
                "all" => false,
                "any" => true,
                _ => return None,
            };
            let mut result = Some(!decisive);
            for value in values {
                if value == Some(decisive) {
                    return value;
                }
                if value.is_none() {
                    result = None;
                }
            }
            result
        }
    }
}
