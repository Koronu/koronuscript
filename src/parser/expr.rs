use crate::ast::expr::{BinaryOp, Expr, UnaryOp};
use crate::error::KoronuError;
use crate::lexer::{Token, TokenKind};
use crate::value::Value;

pub struct ExprParser<'a> {
    tokens: &'a [Token],
    pub pos: usize,
}

impl<'a> ExprParser<'a> {
    pub fn new(tokens: &'a [Token], pos: usize) -> Self {
        Self { tokens, pos }
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn current(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    pub fn advance(&mut self) -> Option<&Token> {
        let t = self.tokens.get(self.pos);
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    pub fn parse_expression(&mut self) -> Result<Expr, KoronuError> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, KoronuError> {
        let mut left = self.parse_and()?;
        while matches!(self.current().map(|t| &t.kind), Some(TokenKind::Or)) {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::Binary {
                op: BinaryOp::Or,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, KoronuError> {
        let mut left = self.parse_not()?;
        while matches!(self.current().map(|t| &t.kind), Some(TokenKind::And)) {
            self.advance();
            let right = self.parse_not()?;
            left = Expr::Binary {
                op: BinaryOp::And,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<Expr, KoronuError> {
        if matches!(self.current().map(|t| &t.kind), Some(TokenKind::Not)) {
            self.advance();
            let inner = self.parse_not()?;
            return Ok(Expr::Unary { op: UnaryOp::Not, expr: Box::new(inner) });
        }
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Result<Expr, KoronuError> {
        let mut left = self.parse_additive()?;
        loop {
            let op = match self.current().map(|t| &t.kind) {
                Some(TokenKind::EqEq) => BinaryOp::Eq,
                Some(TokenKind::NotEq) => BinaryOp::NotEq,
                Some(TokenKind::Lt) => BinaryOp::Lt,
                Some(TokenKind::Gt) => BinaryOp::Gt,
                Some(TokenKind::Le) => BinaryOp::Le,
                Some(TokenKind::Ge) => BinaryOp::Ge,
                _ => break,
            };
            self.advance();
            let right = self.parse_additive()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, KoronuError> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = match self.current().map(|t| &t.kind) {
                Some(TokenKind::Plus) => BinaryOp::Add,
                Some(TokenKind::Minus) => BinaryOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_multiplicative()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, KoronuError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.current().map(|t| &t.kind) {
                Some(TokenKind::Star) => BinaryOp::Mul,
                Some(TokenKind::Slash) => BinaryOp::Div,
                Some(TokenKind::Percent) => BinaryOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, KoronuError> {
        if matches!(self.current().map(|t| &t.kind), Some(TokenKind::Minus)) {
            self.advance();
            let expr = self.parse_unary()?;
            return Ok(Expr::Unary { op: UnaryOp::Neg, expr: Box::new(expr) });
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<Expr, KoronuError> {
        let mut expr = self.parse_primary()?;
        loop {
            if matches!(self.current().map(|t| &t.kind), Some(TokenKind::Dot)) {
                let tok = self.current().cloned().unwrap();
                self.advance();
                let key = match self.current().map(|t| t.kind.clone()) {
                    Some(TokenKind::Identifier(k)) => {
                        self.advance();
                        k
                    }
                    _ => {
                        return Err(KoronuError::Parse {
                            line: tok.position.line,
                            column: tok.position.column,
                            message: "expected identifier after '.'".to_string(),
                        });
                    }
                };
                // Check if it's a call: expr.key(...)
                if matches!(self.current().map(|t| &t.kind), Some(TokenKind::LParen)) {
                    // Only works for namespace.function(...) pattern
                    let callee = match &expr {
                        Expr::Variable(n) => format!("{}.{}", n, key),
                        _ => {
                            return Err(KoronuError::Parse {
                                line: tok.position.line,
                                column: tok.position.column,
                                message: "function call must be on a simple identifier".to_string(),
                            });
                        }
                    };
                    self.advance();
                    let mut args = Vec::new();
                    if !matches!(self.current().map(|t| &t.kind), Some(TokenKind::RParen)) {
                        loop {
                            args.push(self.parse_expression()?);
                            match self.current().map(|t| &t.kind) {
                                Some(TokenKind::Comma) => { self.advance(); }
                                Some(TokenKind::RParen) => break,
                                _ => {
                                    return Err(KoronuError::Parse {
                                        line: tok.position.line,
                                        column: tok.position.column,
                                        message: "expected ',' or ')' in function call".to_string(),
                                    });
                                }
                            }
                        }
                    }
                    self.advance();
                    expr = Expr::Call {
                        callee,
                        args,
                        line: tok.position.line,
                        column: tok.position.column,
                    };
                } else {
                    expr = Expr::Dot {
                        target: Box::new(expr),
                        key,
                        line: tok.position.line,
                        column: tok.position.column,
                    };
                }
            } else if matches!(self.current().map(|t| &t.kind), Some(TokenKind::LBracket)) {
                let tok = self.current().cloned().unwrap();
                self.advance();
                let index = self.parse_expression()?;
                match self.current().map(|t| &t.kind) {
                    Some(TokenKind::RBracket) => {
                        self.advance();
                        expr = Expr::Index {
                            target: Box::new(expr),
                            index: Box::new(index),
                            line: tok.position.line,
                            column: tok.position.column,
                        };
                    }
                    _ => {
                        return Err(KoronuError::Parse {
                            line: tok.position.line,
                            column: tok.position.column,
                            message: "expected ']'".to_string(),
                        });
                    }
                }
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, KoronuError> {
        let tok = self.current().cloned().ok_or_else(|| KoronuError::Parse {
            line: 0,
            column: 0,
            message: "expected expression, found end of file".to_string(),
        })?;

        match tok.kind {
            TokenKind::Integer(i) => {
                self.advance();
                Ok(Expr::Literal(Value::Integer(i)))
            }
            TokenKind::Float(f) => {
                self.advance();
                Ok(Expr::Literal(Value::Float(f)))
            }
            TokenKind::StringLit(s) => {
                self.advance();
                Ok(Expr::Literal(Value::String(s)))
            }
            TokenKind::Null => {
                self.advance();
                Ok(Expr::Literal(Value::Null))
            }
            TokenKind::True => {
                self.advance();
                Ok(Expr::Literal(Value::Bool(true)))
            }
            TokenKind::False => {
                self.advance();
                Ok(Expr::Literal(Value::Bool(false)))
            }
            TokenKind::Ask => {
                self.advance();
                if let Some(Token { kind: TokenKind::AskText(prompt), .. }) = self.current().cloned() {
                    self.advance();
                    Ok(Expr::Ask { prompt })
                } else {
                    Err(KoronuError::Parse {
                        line: tok.position.line,
                        column: tok.position.column,
                        message: "expected '(' after 'ask'".to_string(),
                    })
                }
            }
            TokenKind::LBracket => {
                self.advance();
                let mut items = Vec::new();
                if !matches!(self.current().map(|t| &t.kind), Some(TokenKind::RBracket)) {
                    loop {
                        items.push(self.parse_expression()?);
                        match self.current().map(|t| &t.kind) {
                            Some(TokenKind::Comma) => { self.advance(); }
                            Some(TokenKind::RBracket) => break,
                            _ => {
                                return Err(KoronuError::Parse {
                                    line: tok.position.line,
                                    column: tok.position.column,
                                    message: "expected ',' or ']' in array literal".to_string(),
                                });
                            }
                        }
                    }
                }
                if matches!(self.current().map(|t| &t.kind), Some(TokenKind::RBracket)) {
                    self.advance();
                }
                Ok(Expr::ArrayLit(items))
            }
            TokenKind::LBrace => {
                self.advance();
                let mut pairs: Vec<(String, Expr)> = Vec::new();
                if !matches!(self.current().map(|t| &t.kind), Some(TokenKind::RBrace)) {
                    loop {
                        let key = match self.current().map(|t| t.kind.clone()) {
                            Some(TokenKind::StringLit(s)) => {
                                self.advance();
                                s
                            }
                            Some(TokenKind::Identifier(s)) => {
                                self.advance();
                                s
                            }
                            _ => {
                                return Err(KoronuError::Parse {
                                    line: tok.position.line,
                                    column: tok.position.column,
                                    message: "expected string key in dict literal".to_string(),
                                });
                            }
                        };
                        if !matches!(self.current().map(|t| &t.kind), Some(TokenKind::Colon)) {
                            return Err(KoronuError::Parse {
                                line: tok.position.line,
                                column: tok.position.column,
                                message: "expected ':' after key".to_string(),
                            });
                        }
                        self.advance();
                        let v = self.parse_expression()?;
                        pairs.push((key, v));
                        match self.current().map(|t| &t.kind) {
                            Some(TokenKind::Comma) => { self.advance(); }
                            Some(TokenKind::RBrace) => break,
                            _ => {
                                return Err(KoronuError::Parse {
                                    line: tok.position.line,
                                    column: tok.position.column,
                                    message: "expected ',' or '}' in dict literal".to_string(),
                                });
                            }
                        }
                    }
                }
                if matches!(self.current().map(|t| &t.kind), Some(TokenKind::RBrace)) {
                    self.advance();
                }
                Ok(Expr::DictLit(pairs))
            }
            TokenKind::Identifier(name) => {
                self.advance();
                if matches!(self.current().map(|t| &t.kind), Some(TokenKind::LParen)) {
                    self.advance();
                    let mut args = Vec::new();
                    if !matches!(self.current().map(|t| &t.kind), Some(TokenKind::RParen)) {
                        loop {
                            args.push(self.parse_expression()?);
                            match self.current().map(|t| &t.kind) {
                                Some(TokenKind::Comma) => { self.advance(); }
                                Some(TokenKind::RParen) => break,
                                _ => {
                                    return Err(KoronuError::Parse {
                                        line: tok.position.line,
                                        column: tok.position.column,
                                        message: "expected ',' or ')' in function call".to_string(),
                                    });
                                }
                            }
                        }
                    }
                    self.advance();
                    Ok(Expr::Call {
                        callee: name,
                        args,
                        line: tok.position.line,
                        column: tok.position.column,
                    })
                } else {
                    Ok(Expr::Variable(name))
                }
            }
            TokenKind::LParen => {
                self.advance();
                let inner = self.parse_expression()?;
                match self.current().map(|t| &t.kind) {
                    Some(TokenKind::RParen) => {
                        self.advance();
                        Ok(Expr::Grouping(Box::new(inner)))
                    }
                    _ => Err(KoronuError::Parse {
                        line: tok.position.line,
                        column: tok.position.column,
                        message: "expected ')' after expression".to_string(),
                    }),
                }
            }
            _ => Err(KoronuError::Parse {
                line: tok.position.line,
                column: tok.position.column,
                message: "expected expression".to_string(),
            }),
        }
    }
}
