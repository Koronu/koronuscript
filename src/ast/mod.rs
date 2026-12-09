pub mod expr;

pub use expr::{BinaryOp, Expr, UnaryOp};

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Print {
        text: String,
        exprs: Vec<Expr>,
    },
    VarDecl {
        keyword: String,
        name: String,
        value: Expr,
        line: usize,
        column: usize,
    },
    MultiVarDecl {
        keyword: String,
        entries: Vec<(String, Expr)>,
        line: usize,
        column: usize,
    },
    Assign {
        keyword: String,
        value: Expr,
        op: Option<crate::ast::expr::BinaryOp>,
        line: usize,
        column: usize,
    },
    IndexAssign {
        target_keyword: String,
        index: Expr,
        value: Expr,
        line: usize,
        column: usize,
    },
    DotAssign {
        target_keyword: String,
        key: String,
        value: Expr,
        line: usize,
        column: usize,
    },
    ExprStmt {
        expr: Expr,
        line: usize,
        column: usize,
    },
    If {
        condition: Expr,
        then_branch: Vec<Node>,
        else_branch: Option<Vec<Node>>,
        line: usize,
        column: usize,
    },
    While {
        condition: Expr,
        body: Vec<Node>,
        line: usize,
        column: usize,
    },
    DoWhile {
        body: Vec<Node>,
        condition: Expr,
        line: usize,
        column: usize,
    },
    For {
        keyword: String,
        start: Expr,
        end: Expr,
        step: Option<Expr>,
        body: Vec<Node>,
        line: usize,
        column: usize,
    },
    Break {
        line: usize,
        column: usize,
    },
    Continue {
        line: usize,
        column: usize,
    },
    FuncDecl {
        keyword: String,
        params: Vec<String>,
        body: Vec<Node>,
        line: usize,
        column: usize,
    },
    NativeDecl {
        keyword: String,
        params: Vec<String>,
        line: usize,
        column: usize,
    },
    Import {
        module: String,
        line: usize,
        column: usize,
    },
    Return {
        value: Option<Expr>,
        line: usize,
        column: usize,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub nodes: Vec<Node>,
}
