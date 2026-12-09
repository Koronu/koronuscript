use crate::ast::Node;
use crate::error::KoronuError;
use crate::lexer::TokenKind;

use super::expr::ExprParser;
use super::stmt::Parser;

impl<'a> Parser<'a> {
    pub fn parse_func_like(&mut self) -> Node {
        let tok = self.peek().cloned().unwrap();
        match tok.kind {
            TokenKind::Func => self.parse_func(),
            TokenKind::Native => self.parse_native(),
            TokenKind::Return => self.parse_return(),
            _ => unreachable!(),
        }
    }

    pub fn parse_native(&mut self) -> Node {
        let n_tok = self.advance().cloned().unwrap();
        let line = n_tok.position.line;
        let column = n_tok.position.column;

        self.skip_newlines();
        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::GtGt)) {
            self.errors.push(KoronuError::Parse {
                line, column,
                message: "expected '>>' after 'native'".to_string(),
            });
            self.skip_to_end_of_line();
            return Node::NativeDecl {
                keyword: String::new(),
                params: Vec::new(),
                line, column,
            };
        }
        self.advance();

        let kw = match self.peek().map(|t| t.kind.clone()) {
            Some(TokenKind::Identifier(name)) => {
                self.advance();
                name
            }
            _ => {
                self.errors.push(KoronuError::Parse {
                    line, column,
                    message: "expected native function name after '>>'".to_string(),
                });
                self.skip_to_end_of_line();
                return Node::NativeDecl {
                    keyword: String::new(),
                    params: Vec::new(),
                    line, column,
                };
            }
        };

        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::LParen)) {
            self.errors.push(KoronuError::Parse {
                line, column,
                message: "expected '(' after native function name".to_string(),
            });
            self.skip_to_end_of_line();
            return Node::NativeDecl {
                keyword: kw,
                params: Vec::new(),
                line, column,
            };
        }
        self.advance();

        let mut params = Vec::new();
        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::RParen)) {
            loop {
                if let Some(name) = self.expect_param_name() {
                    params.push(name);
                } else {
                    break;
                }
                match self.peek().map(|t| &t.kind) {
                    Some(TokenKind::Comma) => { self.advance(); }
                    Some(TokenKind::RParen) => break,
                    _ => break,
                }
            }
        }
        if matches!(self.peek().map(|t| &t.kind), Some(TokenKind::RParen)) {
            self.advance();
        }

        Node::NativeDecl {
            keyword: kw,
            params,
            line, column,
        }
    }

    pub fn parse_func(&mut self) -> Node {
        let f_tok = self.advance().cloned().unwrap();
        let line = f_tok.position.line;
        let column = f_tok.position.column;

        self.skip_newlines();

        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::GtGt)) {
            self.errors.push(KoronuError::Parse {
                line,
                column,
                message: "expected '>>' after 'func'".to_string(),
            });
            self.skip_to_end_of_line();
            return self.bad_func(line, column);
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
                    message: "expected function name after '>>'".to_string(),
                });
                self.skip_to_end_of_line();
                return self.bad_func(line, column);
            }
        };

        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::LParen)) {
            self.errors.push(KoronuError::Parse {
                line,
                column,
                message: "expected '(' after function name".to_string(),
            });
            self.skip_to_end_of_line();
            return self.bad_func(line, column);
        }
        self.advance();

        let mut params = Vec::new();
        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::RParen)) {
            loop {
                if let Some(name) = self.expect_param_name() {
                    params.push(name);
                } else {
                    self.errors.push(KoronuError::Parse {
                        line,
                        column,
                        message: "expected parameter name".to_string(),
                    });
                    break;
                }
                match self.peek().map(|t| &t.kind) {
                    Some(TokenKind::Comma) => {
                        self.advance();
                    }
                    Some(TokenKind::RParen) => break,
                    _ => {
                        self.errors.push(KoronuError::Parse {
                            line,
                            column,
                            message: "expected ',' or ')' in parameters".to_string(),
                        });
                        break;
                    }
                }
            }
        }
        if matches!(self.peek().map(|t| &t.kind), Some(TokenKind::RParen)) {
            self.advance();
        } else {
            self.errors.push(KoronuError::Parse {
                line,
                column,
                message: "expected ')' after parameters".to_string(),
            });
            self.skip_to_end_of_line();
            return self.bad_func(line, column);
        }

        self.skip_newlines();
        if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::LBrace)) {
            self.errors.push(KoronuError::Parse {
                line,
                column,
                message: "expected '{' before function body".to_string(),
            });
            self.skip_to_end_of_line();
            return self.bad_func(line, column);
        }
        self.advance();
        let body = self.parse_block();

        Node::FuncDecl {
            keyword: kw,
            params,
            body,
            line,
            column,
        }
    }

    pub fn parse_return(&mut self) -> Node {
        let r_tok = self.advance().cloned().unwrap();
        let line = r_tok.position.line;
        let column = r_tok.position.column;

        if matches!(
            self.peek().map(|t| &t.kind),
            Some(TokenKind::Newline) | Some(TokenKind::Eof) | Some(TokenKind::RBrace)
        ) {
            return Node::Return {
                value: None,
                line,
                column,
            };
        }

        let mut ep = ExprParser::new(self.tokens, self.pos);
        match ep.parse_expression() {
            Ok(value) => {
                self.pos = ep.position();
                Node::Return {
                    value: Some(value),
                    line,
                    column,
                }
            }
            Err(e) => {
                self.errors.push(e);
                self.skip_to_end_of_line();
                Node::Return {
                    value: None,
                    line,
                    column,
                }
            }
        }
    }

    fn expect_param_name(&mut self) -> Option<String> {
        let tok = self.peek()?.clone();
        let name = match &tok.kind {
            TokenKind::Identifier(n) => n.clone(),
            TokenKind::If => "if".to_string(),
            TokenKind::Else => "else".to_string(),
            TokenKind::While => "while".to_string(),
            TokenKind::Do => "do".to_string(),
            TokenKind::For => "for".to_string(),
            TokenKind::To => "to".to_string(),
            TokenKind::Step => "step".to_string(),
            TokenKind::Break => "break".to_string(),
            TokenKind::Continue => "continue".to_string(),
            TokenKind::Func => "func".to_string(),
            TokenKind::Native => "native".to_string(),
            TokenKind::Return => "return".to_string(),
            TokenKind::Import => "import".to_string(),
            TokenKind::And => "AND".to_string(),
            TokenKind::Or => "OR".to_string(),
            TokenKind::Not => "NOT".to_string(),
            TokenKind::Null => "null".to_string(),
            TokenKind::True => "true".to_string(),
            TokenKind::False => "false".to_string(),
            _ => return None,
        };
        self.advance();
        Some(name)
    }

    fn bad_func(&self, line: usize, column: usize) -> Node {
        Node::FuncDecl {
            keyword: String::new(),
            params: Vec::new(),
            body: Vec::new(),
            line,
            column,
        }
    }
}
