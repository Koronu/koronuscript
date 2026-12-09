use std::io::{self, Write};

pub trait Runtime {
    fn print(&mut self, text: &str);
    fn print_inline(&mut self, text: &str);
    fn read_line(&mut self) -> io::Result<String>;
}

#[derive(Default)]
pub struct StdRuntime;

impl Runtime for StdRuntime {
    fn print(&mut self, text: &str) {
        println!("{}", text);
    }

    fn print_inline(&mut self, text: &str) {
        print!("{}", text);
        let _ = io::stdout().flush();
    }

    fn read_line(&mut self) -> io::Result<String> {
        let mut buf = String::new();
        io::stdin().read_line(&mut buf)?;
        let trimmed = buf.trim_end_matches(['\n', '\r']).to_string();
        Ok(trimmed)
    }
}
