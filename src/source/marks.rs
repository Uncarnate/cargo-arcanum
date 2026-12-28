//! The part of the syntax tree that gets engraved. No name resolution, macro
//! expansion, or type inference. We only claim recursion for obvious calls.
use ra_ap_syntax::{
    AstNode, SyntaxNode, WalkEvent,
    ast::{self, HasName, RangeItem},
    match_ast,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Module,
    Function,
    Type,
    Variant,
    Param,
    Local,
    Use,
    Call,
    Recur,
    Loop,
    Branch,
    Arm,
    Operator,
    Literal,
}

impl Role {
    pub fn label(self) -> &'static str {
        match self {
            Self::Module => "module",
            Self::Function => "function",
            Self::Type => "type",
            Self::Variant => "variant",
            Self::Param => "parameter",
            Self::Local => "binding",
            Self::Use => "reference",
            Self::Call => "call",
            Self::Recur => "recursive call",
            Self::Loop => "loop",
            Self::Branch => "branch",
            Self::Arm => "match arm",
            Self::Operator => "operator",
            Self::Literal => "literal",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Mark {
    pub role: Role,
    pub label: String,
}

pub fn trace(root: &SyntaxNode, name: &str) -> Vec<Mark> {
    let mut marks = Vec::new();
    let mut walk = root.preorder();
    while let Some(event) = walk.next() {
        let WalkEvent::Enter(node) = event else {
            continue;
        };
        if ast::AnyAttr::can_cast(node.kind()) {
            walk.skip_subtree();
        } else if let Some((role, label)) = describe(node, name) {
            marks.push(Mark { role, label });
        }
    }
    marks
}

fn path_name(path: ast::Path) -> Option<String> {
    Some(path.segment()?.name_ref()?.text().to_string())
}

fn describe(node: SyntaxNode, name: &str) -> Option<(Role, String)> {
    use Role::*;

    Some(match_ast! {
        match node {
            ast::SelfParam(_) => (Param, "self".into()),
            ast::IdentPat(pat) => {
                let param = pat.syntax().ancestors().any(|n| ast::Param::can_cast(n.kind()));
                (if param { Param } else { Local }, pat.name()?.text().to_string())
            },
            ast::RecordField(field) => (Local, field.name()?.text().to_string()),
            ast::FieldExpr(field) => (Use, field.name_ref()?.text().to_string()),
            ast::Variant(variant) => (Variant, variant.name()?.text().to_string()),
            ast::PathType(ty) => (Type, path_name(ty.path()?)?),
            ast::PathExpr(expr) => {
                if expr.syntax().parent().is_some_and(|n| ast::CallExpr::can_cast(n.kind())) {
                    return None;
                }
                (Use, path_name(expr.path()?)?)
            },
            ast::CallExpr(call) => {
                let ast::Expr::PathExpr(expr) = call.expr()? else { return Some((Call, "()".into())) };
                let path = expr.path()?;
                let target = path_name(path.clone())?;
                let local = path.qualifier().is_none_or(|q| q.as_single_name_ref().is_some_and(|n| n.text() == "Self"));
                (if local && target == name { Recur } else { Call }, target)
            },
            ast::MethodCallExpr(call) => {
                let target = call.name_ref()?.text().to_string();
                let this = matches!(call.receiver()?, ast::Expr::PathExpr(p) if p.syntax().text() == "self");
                (if this && target == name { Recur } else { Call }, target)
            },
            ast::MacroCall(call) => (Call, format!("{}!", path_name(call.path()?)?)),
            ast::WhileExpr(_) => (Loop, "while".into()),
            ast::LoopExpr(_) => (Loop, "loop".into()),
            ast::ForExpr(_) => (Loop, "for".into()),
            ast::IfExpr(_) => (Branch, "if".into()),
            ast::MatchExpr(_) => (Branch, "match".into()),
            ast::MatchArm(_) => (Arm, "=>".into()),
            ast::ClosureExpr(_) => (Operator, "|…|".into()),
            ast::ReturnExpr(_) => (Operator, "return".into()),
            ast::BreakExpr(_) => (Operator, "break".into()),
            ast::ContinueExpr(_) => (Operator, "continue".into()),
            ast::RangeExpr(expr) => (Operator, expr.op_token()?.text().into()),
            ast::TryExpr(_) => (Operator, "?".into()),
            ast::AwaitExpr(_) => (Operator, "await".into()),
            ast::RefExpr(expr) => (Operator, if expr.mut_token().is_some() { "&mut" } else { "&" }.into()),
            ast::PrefixExpr(expr) => (Operator, expr.op_token()?.text().into()),
            ast::BinExpr(expr) => (Operator, expr.op_token()?.text().into()),
            // Never transcribe arbitrary strings from the source onto a poster.
            ast::Literal(lit) => {
                use ast::LiteralKind::*;
                let label = match lit.kind() {
                    IntNumber(_) => "integer",
                    FloatNumber(_) => "float",
                    String(_) => "string",
                    ByteString(_) => "byte string",
                    CString(_) => "C string",
                    Char(_) => "character",
                    Byte(_) => "byte",
                    Bool(_) => "boolean",
                };
                (Literal, label.into())
            },
            _ => return None,
        }
    })
}
