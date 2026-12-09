use crate::ast::{Expr, Node};
use crate::error::KoronuError;
use crate::lexer::TokenKind;

use super::expr::ExprParser;
use super::stmt::Parser;

impl<'a> Parser<'a> {
    pub fn parse_if(&mut self) -> Node {
        let if_tok = self.advance().cloned().unwrap();
        let line = if_tok.position.line;
        let column = if_tok.position.column;

        let mut ep = ExprParser::new(self.tokens, self.pos);
        let condition = match ep.parse_expression() {
            Ok(c) => c,
            Err(e) => {
                self.errors.push(e);
                self.skip_to_end_of_line();
                return Node::If {
                    condition: Expr::Literal(crate::value::Value::Bool(false)),
                    then_branch: Vec::new(),
                    else_branch: None,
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
                message: "expected '{' after if condition".to_string(),
            });
            self.skip_to_end_of_line();
            return Node::If {
                condition,
                then_branch: Vec::new(),
                else_branch: None,
                line,
                column,
            };
        }
        self.advance();
        let then_branch = self.parse_block();

        self.skip_newlines();
        let else_branch = if matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Else)) {
            self.advance();
            self.skip_newlines();
            if matches!(self.peek().map(|t| &t.kind), Some(TokenKind::If)) {
                let nested_if = self.parse_if();
                Some(vec![nested_if])
            } else if matches!(self.peek().map(|t| &t.kind), Some(TokenKind::LBrace)) {
                self.advance();
                Some(self.parse_block())
            } else {
                self.errors.push(KoronuError::Parse {
                    line,
                    column,
                    message: "expected '{' or 'if' after else".to_string(),
                });
                None
            }
        } else {
            None
        };

        Node::If {
            condition,
            then_branch,
            else_branch,
            line,
            column,
        }
    }
}
