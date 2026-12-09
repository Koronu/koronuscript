use thiserror::Error;

#[derive(Debug, Error)]
pub enum KoronuError {
    #[error("I/O error while reading '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("invalid file extension: expected '.kst', got '{0}'")]
    InvalidExtension(String),

    #[error("lexer error at line {line}, column {column}: {message}")]
    Lex {
        line: usize,
        column: usize,
        message: String,
    },

    #[error("parse error at line {line}, column {column}: {message}")]
    Parse {
        line: usize,
        column: usize,
        message: String,
    },

    #[error("runtime error: {0}")]
    Runtime(String),

    #[error("{0}")]
    Cli(String),

    #[error("multiple errors")]
    Multiple(Vec<KoronuError>),

    #[error("library '{module}': {message}")]
    Library {
        module: String,
        message: String,
    },
}

pub fn format_error(err: &KoronuError) -> String {
    match err {
        KoronuError::Multiple(errs) => {
            let mut out = String::new();
            out.push_str(&format!(
                "\x1b[1;31merror:\x1b[0m {} error{} found:\n",
                errs.len(),
                if errs.len() == 1 { "" } else { "s" }
            ));
            for e in errs {
                out.push_str(&format!("  \x1b[1;31m-\x1b[0m {}\n", e));
            }
            out.trim_end().to_string()
        }
        KoronuError::Library { module, message } => format!(
            "\x1b[1;35mlibrary '{}':\x1b[0m {}",
            module, message
        ),
        other => format!("\x1b[1;31merror:\x1b[0m {}", other),
    }
}

impl From<clap::Error> for KoronuError {
    fn from(e: clap::Error) -> Self {
        KoronuError::Cli(e.to_string())
    }
}
