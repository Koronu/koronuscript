use crate::error::KoronuError;

use super::token::{Position, TokenKind};

pub struct Lexer<'a> {
    pub chars: Vec<char>,
    pub idx: usize,
    pub line: usize,
    pub column: usize,
    pub _src: &'a str,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            chars: src.chars().collect(),
            idx: 0,
            line: 1,
            column: 1,
            _src: src,
        }
    }

    pub fn peek(&self) -> Option<char> {
        self.chars.get(self.idx).copied()
    }

    pub fn peek_next(&self) -> Option<char> {
        self.chars.get(self.idx + 1).copied()
    }

    pub fn advance(&mut self) -> Option<char> {
        let c = self.chars.get(self.idx).copied()?;
        self.idx += 1;
        if c == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(c)
    }

    pub fn position(&self) -> Position {
        Position {
            line: self.line,
            column: self.column,
        }
    }

    pub fn skip_line_comment(&mut self) {
        while let Some(c) = self.peek() {
            if c == '\n' {
                break;
            }
            self.advance();
        }
    }

    pub fn skip_block_comment(&mut self, open_pos: Position) -> Result<(), KoronuError> {
        loop {
            match self.peek() {
                Some('*') if self.peek_next() == Some('/') => {
                    self.advance();
                    self.advance();
                    return Ok(());
                }
                Some(_) => {
                    self.advance();
                }
                None => {
                    return Err(KoronuError::Lex {
                        line: open_pos.line,
                        column: open_pos.column,
                        message: "unterminated block comment /* ... */".to_string(),
                    });
                }
            }
        }
    }

    pub fn read_identifier(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' {
                s.push(c);
                self.advance();
            } else {
                break;
            }
        }
        s
    }

    pub fn read_number(&mut self) -> TokenKind {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                s.push(c);
                self.advance();
            } else {
                break;
            }
        }
        if self.peek() == Some('.') && self.peek_next().map_or(false, |c| c.is_ascii_digit()) {
            s.push('.');
            self.advance();
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() {
                    s.push(c);
                    self.advance();
                } else {
                    break;
                }
            }
            TokenKind::Float(s.parse().unwrap_or(0.0))
        } else {
            TokenKind::Integer(s.parse().unwrap_or(0))
        }
    }

    pub fn read_string(&mut self) -> Result<String, KoronuError> {
        let mut s = String::new();
        let pos = self.position();
        while let Some(ch) = self.peek() {
            if ch == '"' {
                self.advance();
                return Ok(s);
            } else if ch == '\n' {
                break;
            } else if ch == '\\' {
                self.advance();
                match self.peek() {
                    Some('n') => {
                        s.push('\n');
                        self.advance();
                    }
                    Some('t') => {
                        s.push('\t');
                        self.advance();
                    }
                    Some('r') => {
                        s.push('\r');
                        self.advance();
                    }
                    Some('\\') => {
                        s.push('\\');
                        self.advance();
                    }
                    Some('"') => {
                        s.push('"');
                        self.advance();
                    }
                    Some(other) => {
                        s.push('\\');
                        s.push(other);
                        self.advance();
                    }
                    None => break,
                }
            } else {
                s.push(self.advance().unwrap());
            }
        }
        Err(KoronuError::Lex {
            line: pos.line,
            column: pos.column,
            message: "unterminated string literal".to_string(),
        })
    }

    pub fn read_paren_text(&mut self, open_pos: Position, name: &str) -> Result<String, KoronuError> {
        let mut s = String::new();
        let mut depth = 0usize;
        loop {
            match self.peek() {
                Some('(') => {
                    depth += 1;
                    s.push(self.advance().unwrap());
                }
                Some(')') => {
                    if depth == 0 {
                        self.advance();
                        return Ok(s);
                    } else {
                        depth -= 1;
                        s.push(self.advance().unwrap());
                    }
                }
                Some('\n') | None => {
                    return Err(KoronuError::Lex {
                        line: open_pos.line,
                        column: open_pos.column,
                        message: format!("unterminated {}(...)", name),
                    });
                }
                Some(_) => {
                    s.push(self.advance().unwrap());
                }
            }
        }
    }
}
