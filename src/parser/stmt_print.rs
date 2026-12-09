use crate::ast::Node;
use crate::error::KoronuError;
use crate::lexer::TokenKind;

use super::stmt::{try_parse_full_expr, Parser};

impl<'a> Parser<'a> {
    pub fn parse_print(&mut self) -> Option<Node> {
        let tok = self.peek()?.clone();
        self.advance();
        if let Some(t) = self.peek().cloned() {
            if let TokenKind::PrintText(text) = t.kind {
                let exprs = try_parse_full_expr(&text);
                self.advance();
                Some(Node::Print { text, exprs })
            } else {
                self.errors.push(KoronuError::Parse {
                    line: tok.position.line,
                    column: tok.position.column,
                    message: "expected '(' after 'print'".to_string(),
                });
                self.skip_to_end_of_line();
                None
            }
        } else {
            self.errors.push(KoronuError::Parse {
                line: tok.position.line,
                column: tok.position.column,
                message: "expected '(' after 'print'".to_string(),
            });
            None
        }
    }
}
