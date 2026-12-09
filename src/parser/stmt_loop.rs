use crate::ast::{Expr, Node};
use crate::error::KoronuError;
use crate::lexer::TokenKind;

use super::expr::ExprParser;
use super::stmt::Parser;

impl<'a> Parser<'a> {
    pub fn parse_loop(&mut self) -> Node {
        let tok = self.peek().cloned().unwrap();
        match tok.kind {
            TokenKind::While => self.parse_while(),
            TokenKind::Do => self.parse_do_while(),
            _ => unreachable!(),
        }
    }

    pub fn parse_while(&mut self) -> Node {
        let w_tok = self.advance().cloned().unwrap();
        let line = w_tok.position.line;
        let column = w_tok.position.column;

        let mut ep = ExprParser::new(self.tokens, self.pos);
        let condition = match ep.parse_expression() {
            Ok(c) => c,
            Err(e) => {
                self.errors.push(e);
                self.skip_to_end_of_line();
                return Node::While {
                    condition: Expr::Literal(crate::value::Value::Bool(false)),
                    body: Vec::new(),
                    line,
                    column,
                };
            }
        };
        self.pos = ep.position();

        self.skip_newlines();
        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::LBrace)) {
            self.errors.push(KoronuError::Parse {
                line,
                column,
                message: "expected '{' after while condition".to_string(),
            });
            self.skip_to_end_of_line();
            return Node::While {
                condition,
                body: Vec::new(),
                line,
                column,
            };
        }
        self.advance();
        let body = self.parse_block();

        Node::While {
            condition,
            body,
            line,
            column,
        }
    }

    pub fn parse_do_while(&mut self) -> Node {
        let d_tok = self.advance().cloned().unwrap();
        let line = d_tok.position.line;
        let column = d_tok.position.column;

        self.skip_newlines();
        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::LBrace)) {
            self.errors.push(KoronuError::Parse {
                line,
                column,
                message: "expected '{' after 'do'".to_string(),
            });
            self.skip_to_end_of_line();
            return Node::DoWhile {
                body: Vec::new(),
                condition: Expr::Literal(crate::value::Value::Bool(false)),
                line,
                column,
            };
        }
        self.advance();
        let body = self.parse_block();

        self.skip_newlines();
        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::While)) {
            self.errors.push(KoronuError::Parse {
                line,
                column,
                message: "expected 'while' after do block".to_string(),
            });
            self.skip_to_end_of_line();
            return Node::DoWhile {
                body,
                condition: Expr::Literal(crate::value::Value::Bool(false)),
                line,
                column,
            };
        }
        self.advance();

        let mut ep = ExprParser::new(self.tokens, self.pos);
        let condition = match ep.parse_expression() {
            Ok(c) => c,
            Err(e) => {
                self.errors.push(e);
                self.skip_to_end_of_line();
                Expr::Literal(crate::value::Value::Bool(false))
            }
        };
        self.pos = ep.position();

        Node::DoWhile {
            body,
            condition,
            line,
            column,
        }
    }

    pub fn parse_for(&mut self) -> Node {
        let f_tok = self.advance().cloned().unwrap();
        let line = f_tok.position.line;
        let column = f_tok.position.column;

        self.skip_newlines();

        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::GtGt)) {
            self.errors.push(KoronuError::Parse {
                line,
                column,
                message: "expected '>>' after 'for'".to_string(),
            });
            self.skip_to_end_of_line();
            return self.bad_for(line, column);
        }
        self.advance();

        let kw = match self.peek().map(|t| t.kind.clone()) {
            Some(TokenKind::Identifier(name)) => {
                self.advance();
                name
            }
            _ => {
                self.errors.push(KoronuError::Parse {
                    line,
                    column,
                    message: "expected loop variable name after '>>'".to_string(),
                });
                self.skip_to_end_of_line();
                return self.bad_for(line, column);
            }
        };

        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Assign)) {
            self.errors.push(KoronuError::Parse {
                line,
                column,
                message: "expected '=' after loop variable name".to_string(),
            });
            self.skip_to_end_of_line();
            return self.bad_for(line, column);
        }
        self.advance();

        let mut ep = ExprParser::new(self.tokens, self.pos);
        let start = match ep.parse_expression() {
            Ok(e) => e,
            Err(e) => {
                self.errors.push(e);
                self.skip_to_end_of_line();
                return self.bad_for(line, column);
            }
        };
        self.pos = ep.position();

        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::To)) {
            self.errors.push(KoronuError::Parse {
                line,
                column,
                message: "expected 'to' in for loop".to_string(),
            });
            self.skip_to_end_of_line();
            return self.bad_for(line, column);
        }
        self.advance();

        let mut ep = ExprParser::new(self.tokens, self.pos);
        let end = match ep.parse_expression() {
            Ok(e) => e,
            Err(e) => {
                self.errors.push(e);
                self.skip_to_end_of_line();
                return self.bad_for(line, column);
            }
        };
        self.pos = ep.position();

        let mut step = None;
        if matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Step)) {
            self.advance();
            let mut ep = ExprParser::new(self.tokens, self.pos);
            match ep.parse_expression() {
                Ok(s) => {
                    step = Some(s);
                    self.pos = ep.position();
                }
                Err(e) => {
                    self.errors.push(e);
                    self.skip_to_end_of_line();
                }
            }
        }

        self.skip_newlines();
        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::LBrace)) {
            self.errors.push(KoronuError::Parse {
                line,
                column,
                message: "expected '{' after for range".to_string(),
            });
            self.skip_to_end_of_line();
            return self.bad_for(line, column);
        }
        self.advance();
        let body = self.parse_block();

        Node::For {
            keyword: kw,
            start,
            end,
            step,
            body,
            line,
            column,
        }
    }

    fn bad_for(&self, line: usize, column: usize) -> Node {
        Node::For {
            keyword: String::new(),
            start: Expr::Literal(crate::value::Value::Integer(0)),
            end: Expr::Literal(crate::value::Value::Integer(0)),
            step: None,
            body: Vec::new(),
            line,
            column,
        }
    }
}
