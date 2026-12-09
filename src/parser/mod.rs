pub mod expr;
pub mod stmt;
pub mod stmt_func;
pub mod stmt_if;
pub mod stmt_loop;
pub mod stmt_print;
pub mod stmt_var;

pub use stmt::{parse, ParseResult};
