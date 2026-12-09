use crate::value::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Literal(Value),
    Variable(String),
    Ask { prompt: String },
    Call {
        callee: String,
        args: Vec<Expr>,
        line: usize,
        column: usize,
    },
    Index {
        target: Box<Expr>,
        index: Box<Expr>,
        line: usize,
        column: usize,
    },
    Dot {
        target: Box<Expr>,
        key: String,
        line: usize,
        column: usize,
    },
    ArrayLit(Vec<Expr>),
    DictLit(Vec<(String, Expr)>),
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Grouping(Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    NotEq,
    Lt,
    Gt,
    Le,
    Ge,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
}
