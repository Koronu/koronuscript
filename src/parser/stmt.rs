use std::collections::HashSet;

use crate::ast::{Expr, Node, Program};
use crate::error::KoronuError;
use crate::lexer::{Position, Token, TokenKind};

use super::expr::ExprParser;

pub struct ParseResult {
    pub program: Option<Program>,
    pub errors: Vec<KoronuError>,
}

pub struct Parser<'a> {
    pub tokens: &'a [Token],
    pub pos: usize,
    pub used_keywords: HashSet<String>,
    pub errors: Vec<KoronuError>,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token]) -> Self {
        Self {
            tokens,
            pos: 0,
            used_keywords: HashSet::new(),
            errors: Vec::new(),
        }
    }

    pub fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    pub fn advance(&mut self) -> Option<&Token> {
        let t = self.tokens.get(self.pos);
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    pub fn skip_newlines(&mut self) {
        while matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Newline)) {
            self.advance();
        }
    }

    pub fn skip_to_end_of_line(&mut self) {
        while self.pos < self.tokens.len() {
            match self.tokens[self.pos].kind {
                TokenKind::Newline | TokenKind::Eof => return,
                _ => self.pos += 1,
            }
        }
    }

    pub fn parse_program(&mut self) -> Vec<Node> {
        let mut nodes = Vec::new();
        loop {
            self.skip_newlines();
            match self.peek().map(|t| &t.kind) {
                None => break,
                Some(TokenKind::Eof) => break,
                _ => {
                    if let Some(n) = self.parse_statement() {
                        nodes.push(n);
                    }
                }
            }
        }
        nodes
    }

    pub fn parse_block(&mut self) -> Vec<Node> {
        let mut nodes = Vec::new();
        loop {
            self.skip_newlines();
            match self.peek().map(|t| &t.kind) {
                Some(TokenKind::RBrace) => {
                    self.advance();
                    break;
                }
                Some(TokenKind::Eof) | None => {
                    let pos = self
                        .tokens
                        .last()
                        .map(|t| t.position)
                        .unwrap_or(Position { line: 1, column: 1 });
                    self.errors.push(KoronuError::Parse {
                        line: pos.line,
                        column: pos.column,
                        message: "unterminated block: expected '}'".to_string(),
                    });
                    break;
                }
                _ => {
                    if let Some(n) = self.parse_statement() {
                        nodes.push(n);
                    }
                }
            }
        }
        nodes
    }

    fn parse_statement(&mut self) -> Option<Node> {
        let tok = self.peek().cloned()?;

        match tok.kind {
            TokenKind::Newline => {
                self.advance();
                None
            }
            TokenKind::Eof => None,
            TokenKind::Print => self.parse_print(),
            TokenKind::If => Some(self.parse_if()),
            TokenKind::While | TokenKind::Do => Some(self.parse_loop()),
            TokenKind::For => Some(self.parse_for()),
            TokenKind::Func | TokenKind::Return | TokenKind::Native => Some(self.parse_func_like()),
            TokenKind::Import => Some(self.parse_import()),
            TokenKind::Break => {
                self.advance();
                Some(Node::Break {
                    line: tok.position.line,
                    column: tok.position.column,
                })
            }
            TokenKind::Continue => {
                self.advance();
                Some(Node::Continue {
                    line: tok.position.line,
                    column: tok.position.column,
                })
            }
            TokenKind::Else => {
                self.errors.push(KoronuError::Parse {
                    line: tok.position.line,
                    column: tok.position.column,
                    message: "'else' without matching 'if'".to_string(),
                });
                self.skip_to_end_of_line();
                None
            }
            TokenKind::Identifier(kw) => Some(self.parse_var_or_assign(kw, tok.position)),
            TokenKind::RBrace => {
                self.errors.push(KoronuError::Parse {
                    line: tok.position.line,
                    column: tok.position.column,
                    message: "unexpected '}'".to_string(),
                });
                self.advance();
                None
            }
            _ => {
                self.errors.push(KoronuError::Parse {
                    line: tok.position.line,
                    column: tok.position.column,
                    message: "unexpected token at statement start".to_string(),
                });
                self.skip_to_end_of_line();
                None
            }
        }
    }
}

impl<'a> Parser<'a> {
    pub fn parse_import(&mut self) -> Node {
        let i_tok = self.advance().cloned().unwrap();
        let line = i_tok.position.line;
        let column = i_tok.position.column;
        let name = match self.peek().map(|t| t.kind.clone()) {
            Some(TokenKind::Identifier(n)) => {
                self.advance();
                n
            }
            _ => {
                self.errors.push(KoronuError::Parse {
                    line, column,
                    message: "expected module name after 'import'".to_string(),
                });
                self.skip_to_end_of_line();
                return Node::Import {
                    module: String::new(),
                    line, column,
                };
            }
        };
        Node::Import {
            module: name,
            line, column,
        }
    }
}

pub fn parse(tokens: Vec<Token>) -> ParseResult {
    let mut p = Parser::new(&tokens);
    let nodes = p.parse_program();
    if !p.errors.is_empty() {
        return ParseResult { program: None, errors: p.errors };
    }
    ParseResult {
        program: Some(Program { nodes }),
        errors: p.errors,
    }
}

pub fn try_parse_full_expr(text: &str) -> Vec<Expr> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if trimmed.ends_with("\\n") {
        return Vec::new();
    }
    let toks = crate::lexer::tokenize(trimmed);
    if !toks.errors.is_empty() {
        return Vec::new();
    }
    if toks.tokens.len() < 2 {
        return Vec::new();
    }
    let mut ep = ExprParser::new(&toks.tokens, 0);
    if let Ok(e) = ep.parse_expression() {
        if ep.position() + 1 == toks.tokens.len() {
            return vec![e];
        }
    }
    Vec::new()
}
