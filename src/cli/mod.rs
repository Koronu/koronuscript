use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::error::KoronuError;
use crate::interpreter::Interpreter;
use crate::lexer;
use crate::parser;
use crate::runtime::StdRuntime;
use crate::source::SourceFile;
use crate::{LANGUAGE_NAME, LICENSE, NAME, REPOSITORY, VERSION};

#[derive(Parser, Debug)]
#[command(name = "koronu", version = VERSION, about = "Koronuscript Language CLI", disable_version_flag = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    #[arg(long = "version", short = 'V', help = "Show version information")]
    version: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Run { file: PathBuf },
}

pub fn run() -> Result<(), KoronuError> {
    let cli = Cli::parse();

    if cli.version {
        print_version();
        return Ok(());
    }

    match cli.command {
        Some(Commands::Run { file }) => cmd_run(file),
        None => {
            print_version();
            Ok(())
        }
    }
}

fn cmd_run(path: PathBuf) -> Result<(), KoronuError> {
    let src = SourceFile::load(&path)?;
    let lib_base = path
        .canonicalize()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));

    let lex_result = lexer::tokenize(&src.content);
    if !lex_result.errors.is_empty() {
        return Err(KoronuError::Multiple(lex_result.errors));
    }

    let parse_result = parser::parse(lex_result.tokens);
    if !parse_result.errors.is_empty() {
        return Err(KoronuError::Multiple(parse_result.errors));
    }

    let program = parse_result
        .program
        .ok_or_else(|| KoronuError::Runtime("no program produced".to_string()))?;

    let mut interp = Interpreter::new(StdRuntime);
    if let Some(base) = lib_base {
        interp = interp.with_lib_base(base);
    }
    interp.run(program)?;
    Ok(())
}

fn print_version() {
    println!("{} {}", NAME, VERSION);
    println!("{} v{}", LANGUAGE_NAME, VERSION);
    println!("License: {}", LICENSE);
    println!("Repository: {}", REPOSITORY);
}
