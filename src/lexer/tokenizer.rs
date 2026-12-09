use crate::error::KoronuError;

use super::lexer::Lexer;
use super::token::{Position, Token, TokenKind};

pub struct TokenizeResult {
    pub tokens: Vec<Token>,
    pub errors: Vec<KoronuError>,
}

pub fn tokenize(src: &str) -> TokenizeResult {
    let mut lex = Lexer::new(src);
    let mut tokens = Vec::new();
    let mut errors = Vec::new();

    while let Some(c) = lex.peek() {
        let pos = lex.position();

        match c {
            '#' => lex.skip_line_comment(),
            '/' if lex.peek_next() == Some('*') => {
                lex.advance();
                lex.advance();
                if let Err(e) = lex.skip_block_comment(pos) {
                    errors.push(e);
                    break;
                }
            }
            '\n' => {
                lex.advance();
                tokens.push(Token { kind: TokenKind::Newline, position: pos });
            }
            ' ' | '\t' | '\r' => {
                lex.advance();
            }
            '(' => {
                lex.advance();
                tokens.push(Token { kind: TokenKind::LParen, position: pos });
            }
            ')' => {
                lex.advance();
                tokens.push(Token { kind: TokenKind::RParen, position: pos });
            }
            '[' => {
                lex.advance();
                tokens.push(Token { kind: TokenKind::LBracket, position: pos });
            }
            ']' => {
                lex.advance();
                tokens.push(Token { kind: TokenKind::RBracket, position: pos });
            }
            '{' => {
                lex.advance();
                tokens.push(Token { kind: TokenKind::LBrace, position: pos });
            }
            '}' => {
                lex.advance();
                tokens.push(Token { kind: TokenKind::RBrace, position: pos });
            }
            ',' => {
                lex.advance();
                tokens.push(Token { kind: TokenKind::Comma, position: pos });
            }
            ':' => {
                lex.advance();
                tokens.push(Token { kind: TokenKind::Colon, position: pos });
            }
            '.' => {
                lex.advance();
                tokens.push(Token { kind: TokenKind::Dot, position: pos });
            }
            '+' => {
                lex.advance();
                if lex.peek() == Some('=') {
                    lex.advance();
                    tokens.push(Token { kind: TokenKind::PlusAssign, position: pos });
                } else {
                    tokens.push(Token { kind: TokenKind::Plus, position: pos });
                }
            }
            '-' => {
                lex.advance();
                if lex.peek() == Some('=') {
                    lex.advance();
                    tokens.push(Token { kind: TokenKind::MinusAssign, position: pos });
                } else {
                    tokens.push(Token { kind: TokenKind::Minus, position: pos });
                }
            }
            '*' => {
                lex.advance();
                if lex.peek() == Some('=') {
                    lex.advance();
                    tokens.push(Token { kind: TokenKind::StarAssign, position: pos });
                } else {
                    tokens.push(Token { kind: TokenKind::Star, position: pos });
                }
            }
            '/' => {
                lex.advance();
                if lex.peek() == Some('=') {
                    lex.advance();
                    tokens.push(Token { kind: TokenKind::SlashAssign, position: pos });
                } else {
                    tokens.push(Token { kind: TokenKind::Slash, position: pos });
                }
            }
            '%' => {
                lex.advance();
                if lex.peek() == Some('=') {
                    lex.advance();
                    tokens.push(Token { kind: TokenKind::PercentAssign, position: pos });
                } else {
                    tokens.push(Token { kind: TokenKind::Percent, position: pos });
                }
            }
            '=' => {
                lex.advance();
                if lex.peek() == Some('=') {
                    lex.advance();
                    tokens.push(Token { kind: TokenKind::EqEq, position: pos });
                } else {
                    tokens.push(Token { kind: TokenKind::Assign, position: pos });
                }
            }
            '!' => {
                lex.advance();
                if lex.peek() == Some('=') {
                    lex.advance();
                    tokens.push(Token { kind: TokenKind::NotEq, position: pos });
                } else {
                    errors.push(KoronuError::Lex {
                        line: pos.line,
                        column: pos.column,
                        message: "unexpected character '!' (did you mean '!='?)".to_string(),
                    });
                }
            }
            '<' => {
                lex.advance();
                if lex.peek() == Some('=') {
                    lex.advance();
                    tokens.push(Token { kind: TokenKind::Le, position: pos });
                } else {
                    tokens.push(Token { kind: TokenKind::Lt, position: pos });
                }
            }
            '>' => {
                lex.advance();
                if lex.peek() == Some('>') {
                    lex.advance();
                    tokens.push(Token { kind: TokenKind::GtGt, position: pos });
                } else if lex.peek() == Some('=') {
                    lex.advance();
                    tokens.push(Token { kind: TokenKind::Ge, position: pos });
                } else {
                    tokens.push(Token { kind: TokenKind::Gt, position: pos });
                }
            }
            '"' => {
                lex.advance();
                match lex.read_string() {
                    Ok(s) => tokens.push(Token { kind: TokenKind::StringLit(s), position: pos }),
                    Err(e) => errors.push(e),
                }
            }
            c if c.is_ascii_digit() => {
                let kind = lex.read_number();
                tokens.push(Token { kind, position: pos });
            }
            c if c.is_alphabetic() || c == '_' => {
                let word = lex.read_identifier();
                if word == "print" && lex.peek() == Some('(') {
                    lex.advance();
                    match lex.read_paren_text(pos, "print") {
                        Ok(text) => {
                            tokens.push(Token { kind: TokenKind::Print, position: pos });
                            tokens.push(Token { kind: TokenKind::PrintText(text), position: pos });
                        }
                        Err(e) => {
                            errors.push(e);
                            break;
                        }
                    }
                } else if word == "ask" && lex.peek() == Some('(') {
                    lex.advance();
                    match lex.read_paren_text(pos, "ask") {
                        Ok(text) => {
                            tokens.push(Token { kind: TokenKind::Ask, position: pos });
                            tokens.push(Token { kind: TokenKind::AskText(text), position: pos });
                        }
                        Err(e) => {
                            errors.push(e);
                            break;
                        }
                    }
                } else {
                    let kind = match word.as_str() {
                        "if" => TokenKind::If,
                        "else" => TokenKind::Else,
                        "while" => TokenKind::While,
                        "do" => TokenKind::Do,
                        "for" => TokenKind::For,
                        "to" => TokenKind::To,
                        "step" => TokenKind::Step,
                        "break" => TokenKind::Break,
                        "continue" => TokenKind::Continue,
                        "func" => TokenKind::Func,
                        "native" => TokenKind::Native,
                        "return" => TokenKind::Return,
                        "import" => TokenKind::Import,
                        "AND" => TokenKind::And,
                        "OR" => TokenKind::Or,
                        "NOT" => TokenKind::Not,
                        "null" => TokenKind::Null,
                        "true" => TokenKind::True,
                        "false" => TokenKind::False,
                        _ => TokenKind::Identifier(word),
                    };
                    tokens.push(Token { kind, position: pos });
                }
            }
            _ => {
                errors.push(KoronuError::Lex {
                    line: pos.line,
                    column: pos.column,
                    message: format!("unexpected character '{}'", c),
                });
                lex.advance();
            }
        }
    }

    let eof_pos = Position { line: lex.line, column: lex.column };
    tokens.push(Token { kind: TokenKind::Eof, position: eof_pos });

    TokenizeResult { tokens, errors }
}
