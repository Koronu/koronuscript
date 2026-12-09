use crate::ast::{BinaryOp, Expr, Node};
use crate::error::KoronuError;
use crate::lexer::{Position, TokenKind};

use super::expr::ExprParser;
use super::stmt::Parser;

impl<'a> Parser<'a> {
    pub fn parse_var_or_assign(&mut self, kw: String, pos: Position) -> Node {
        let kw_pos = pos;

        if matches!(self.tokens.get(self.pos + 1).map(|t| &t.kind), Some(TokenKind::GtGt)) {
            if self.used_keywords.contains(&kw) {
                self.errors.push(KoronuError::Parse {
                    line: kw_pos.line,
                    column: kw_pos.column,
                    message: format!(
                        "variable keyword '{}' already used; each variable keyword must be unique",
                        kw
                    ),
                });
                self.skip_to_end_of_line();
                return self.null_expr_stmt(kw_pos);
            }
            // MultiVarDecl: kw >> { ... }
            if matches!(
                self.tokens.get(self.pos + 2).map(|t| &t.kind),
                Some(TokenKind::LBrace)
            ) {
                if self.used_keywords.contains(&kw) {
                    self.errors.push(KoronuError::Parse {
                        line: kw_pos.line,
                        column: kw_pos.column,
                        message: format!(
                            "variable keyword '{}' already used; each variable keyword must be unique",
                            kw
                        ),
                    });
                    self.skip_to_end_of_line();
                    return self.null_expr_stmt(kw_pos);
                }
                self.pos += 3;  // skip kw >> {
                let mut entries: Vec<(String, Expr)> = Vec::new();
                let mut entry_errors = false;
                loop {
                    self.skip_newlines();
                    match self.peek().map(|t| &t.kind) {
                        Some(TokenKind::RBrace) => {
                            self.advance();
                            break;
                        }
                        Some(TokenKind::Eof) | None => {
                            self.errors.push(KoronuError::Parse {
                                line: kw_pos.line,
                                column: kw_pos.column,
                                message: "unterminated multi-variable block".to_string(),
                            });
                            entry_errors = true;
                            break;
                        }
                        Some(TokenKind::Identifier(name)) => {
                            let name_owned = name.clone();
                            self.advance();
                            if !matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Assign)) {
                                self.errors.push(KoronuError::Parse {
                                    line: kw_pos.line,
                                    column: kw_pos.column,
                                    message: "expected '=' in multi-variable entry".to_string(),
                                });
                                entry_errors = true;
                                self.skip_to_end_of_line();
                                continue;
                            }
                            self.advance();
                            let mut ep = ExprParser::new(self.tokens, self.pos);
                            match ep.parse_expression() {
                                Ok(v) => {
                                    entries.push((name_owned, v));
                                    self.pos = ep.position();
                                    self.skip_newlines();
                                }
                                Err(e) => {
                                    self.errors.push(e);
                                    entry_errors = true;
                                    self.skip_to_end_of_line();
                                }
                            }
                        }
                        _ => {
                            self.errors.push(KoronuError::Parse {
                                line: kw_pos.line,
                                column: kw_pos.column,
                                message: "expected name in multi-variable block".to_string(),
                            });
                            entry_errors = true;
                            self.skip_to_end_of_line();
                        }
                    }
                }
                if entry_errors {
                    return self.null_expr_stmt(kw_pos);
                }
                self.used_keywords.insert(kw.clone());
                return Node::MultiVarDecl {
                    keyword: kw,
                    entries,
                    line: kw_pos.line,
                    column: kw_pos.column,
                };
            }

            if let Some(name_tok) = self.tokens.get(self.pos + 2) {
                if let TokenKind::Identifier(name) = &name_tok.kind {
                    let name_owned = name.clone();
                    if name_owned == kw {
                        self.errors.push(KoronuError::Parse {
                            line: kw_pos.line,
                            column: kw_pos.column,
                            message: format!(
                                "variable name '{}' cannot be the same as its variable keyword",
                                name_owned
                            ),
                        });
                        self.skip_to_end_of_line();
                        return self.null_expr_stmt(kw_pos);
                    }
                    if matches!(
                        self.tokens.get(self.pos + 3).map(|t| &t.kind),
                        Some(TokenKind::Assign)
                    ) {
                        let mut ep = ExprParser::new(self.tokens, self.pos + 4);
                        match ep.parse_expression() {
                            Ok(value) => {
                                self.used_keywords.insert(kw.clone());
                                self.pos = ep.position();
                                return Node::VarDecl {
                                    keyword: kw,
                                    name: name_owned,
                                    value,
                                    line: kw_pos.line,
                                    column: kw_pos.column,
                                };
                            }
                            Err(e) => {
                                self.errors.push(e);
                                self.skip_to_end_of_line();
                                return self.null_expr_stmt(kw_pos);
                            }
                        }
                    }
                    self.errors.push(KoronuError::Parse {
                        line: kw_pos.line,
                        column: kw_pos.column,
                        message: "expected '=' after variable name".to_string(),
                    });
                    self.skip_to_end_of_line();
                    return self.null_expr_stmt(kw_pos);
                }
            }
            self.errors.push(KoronuError::Parse {
                line: kw_pos.line,
                column: kw_pos.column,
                message: "expected variable name after '>>'".to_string(),
            });
            self.skip_to_end_of_line();
            return self.null_expr_stmt(kw_pos);
        }

        // Check for dot assignment: kw.name = value
        if matches!(
            self.tokens.get(self.pos + 1).map(|t| &t.kind),
            Some(TokenKind::Dot)
        ) {
            if let Some(name_tok) = self.tokens.get(self.pos + 2) {
                if let TokenKind::Identifier(key) = &name_tok.kind {
                    let key_owned = key.clone();
                    if matches!(
                        self.tokens.get(self.pos + 3).map(|t| &t.kind),
                        Some(TokenKind::Assign)
                    ) {
                        let mut ep = ExprParser::new(self.tokens, self.pos + 4);
                        match ep.parse_expression() {
                            Ok(value) => {
                                self.pos = ep.position();
                                return Node::DotAssign {
                                    target_keyword: kw,
                                    key: key_owned,
                                    value,
                                    line: kw_pos.line,
                                    column: kw_pos.column,
                                };
                            }
                            Err(e) => {
                                self.errors.push(e);
                                self.skip_to_end_of_line();
                                return self.null_expr_stmt(kw_pos);
                            }
                        }
                    }
                }
            }
        }

        // Check for index assignment: kw[...] = value
        if matches!(
            self.tokens.get(self.pos + 1).map(|t| &t.kind),
            Some(TokenKind::LBracket)
        ) {
            // kw [ expr ] = value
            let mut ep = ExprParser::new(self.tokens, self.pos + 2);
            let index = match ep.parse_expression() {
                Ok(e) => e,
                Err(e) => {
                    self.errors.push(e);
                    self.skip_to_end_of_line();
                    return self.null_expr_stmt(kw_pos);
                }
            };
            self.pos = ep.position();
            if !matches!(
                self.tokens.get(self.pos).map(|t| &t.kind),
                Some(TokenKind::RBracket)
            ) {
                self.errors.push(KoronuError::Parse {
                    line: kw_pos.line,
                    column: kw_pos.column,
                    message: "expected ']'".to_string(),
                });
                self.skip_to_end_of_line();
                return self.null_expr_stmt(kw_pos);
            }
            self.pos += 1;
            if !matches!(
                self.tokens.get(self.pos).map(|t| &t.kind),
                Some(TokenKind::Assign)
            ) {
                self.errors.push(KoronuError::Parse {
                    line: kw_pos.line,
                    column: kw_pos.column,
                    message: "expected '=' after ']'".to_string(),
                });
                self.skip_to_end_of_line();
                return self.null_expr_stmt(kw_pos);
            }
            self.pos += 1;
            let mut ep = ExprParser::new(self.tokens, self.pos);
            match ep.parse_expression() {
                Ok(value) => {
                    self.pos = ep.position();
                    return Node::IndexAssign {
                        target_keyword: kw,
                        index,
                        value,
                        line: kw_pos.line,
                        column: kw_pos.column,
                    };
                }
                Err(e) => {
                    self.errors.push(e);
                    self.skip_to_end_of_line();
                    return self.null_expr_stmt(kw_pos);
                }
            }
        }

        let op = match self.tokens.get(self.pos + 1).map(|t| &t.kind) {
            Some(TokenKind::Assign) => Some(None),
            Some(TokenKind::PlusAssign) => Some(Some(BinaryOp::Add)),
            Some(TokenKind::MinusAssign) => Some(Some(BinaryOp::Sub)),
            Some(TokenKind::StarAssign) => Some(Some(BinaryOp::Mul)),
            Some(TokenKind::SlashAssign) => Some(Some(BinaryOp::Div)),
            Some(TokenKind::PercentAssign) => Some(Some(BinaryOp::Mod)),
            _ => None,
        };

        if let Some(inner_op) = op {
            self.advance();
            let mut ep = ExprParser::new(self.tokens, self.pos + 1);
            match ep.parse_expression() {
                Ok(value) => {
                    self.pos = ep.position();
                    return Node::Assign {
                        keyword: kw,
                        value,
                        op: inner_op,
                        line: kw_pos.line,
                        column: kw_pos.column,
                    };
                }
                Err(e) => {
                    self.errors.push(e);
                    self.skip_to_end_of_line();
                    return self.null_expr_stmt(kw_pos);
                }
            }
        }

        if matches!(
            self.tokens.get(self.pos + 1).map(|t| &t.kind),
            Some(TokenKind::LParen)
        ) {
            let mut ep = ExprParser::new(self.tokens, self.pos);
            match ep.parse_expression() {
                Ok(expr) => {
                    self.pos = ep.position();
                    return Node::ExprStmt {
                        expr,
                        line: kw_pos.line,
                        column: kw_pos.column,
                    };
                }
                Err(e) => {
                    self.errors.push(e);
                    self.skip_to_end_of_line();
                    return self.null_expr_stmt(kw_pos);
                }
            }
        }

        self.errors.push(KoronuError::Parse {
            line: kw_pos.line,
            column: kw_pos.column,
            message: format!("unknown statement '{}'", kw),
        });
        self.skip_to_end_of_line();
        self.null_expr_stmt(kw_pos)
    }

    fn null_expr_stmt(&self, pos: Position) -> Node {
        Node::ExprStmt {
            expr: Expr::Literal(crate::value::Value::Null),
            line: pos.line,
            column: pos.column,
        }
    }
}
