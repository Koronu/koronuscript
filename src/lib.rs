pub mod ast;
pub mod cli;
pub mod error;
pub mod interpreter;
pub mod lexer;
pub mod parser;
pub mod runtime;
pub mod source;
pub mod stdlib;
pub mod value;

pub const NAME: &str = "koronu";
pub const VERSION: &str = "1.0.0";
pub const LANGUAGE_NAME: &str = "Koronuscript Language";
pub const LICENSE: &str = "GPL-3.0-or-later";
pub const REPOSITORY: &str = "https://github.com/Koronu/koronuscript";
