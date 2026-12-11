use crate::ast::*;
use crate::lexer::Lexer;
use crate::token::{LexError, Token};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

pub enum ParserError {
    UnexepectedToken {
        expected: String,
        found: Token,
        pos: usize,
    },
    UnexpectedEof,
    LexError(LexError),
}

impl Parser {
    fn peek(&self) -> &Token {
        if self.pos < self.tokens.len() {
            return &self.tokens[self.pos];
        } else {
            return &self.tokens.last();
        }
    }
}
