use crate::ast::*;
use crate::lexer::Lexer;
use crate::token::{LexError, Token};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

pub enum ParserError {
    UnexpectedToken {
        expected: Token,
        found: Token,
        pos: usize,
    },
    UnexpectedEof,
    LexError(LexError),
}

impl Parser {
    //public
    pub fn new(src: &str) -> Result<Self, LexError> {
        let mut lex = Lexer::new(src);
        let mut arr_tokens: Vec<Token> = Vec::new();
        loop {
            let tk = lex.next_token()?;
            if tk == Token::Eof {
                break;
            }
            arr_tokens.push(tk);
        }

        arr_tokens.push(Token::Eof);

        Ok(Self {
            tokens: arr_tokens,
            pos: 0,
        })
    }

    pub fn parse_primary(&mut self) -> Result<Expr, ParserError> {
        let a = self.advance();
        match a {
            Token::Int(i) => return Ok(Expr::Int(*i)),
            Token::Ident(s) => return Ok(Expr::Ident(s.clone())),
            Token::SepLParen => {
                let expr = self.parse_expr()?;
                self.expect(&Token::SepRParen)?;
                return Ok(expr);
            }
            _ => {
                return Err(ParserError::UnexpectedToken {
                    expected: Token::Int(0),
                    found: a.clone(),
                    pos: self.pos - 1,
                });
            }
        }
    }

    pub fn parse_expr(&self) -> Result<Expr, ParserError> {
        todo!()
    }
}

impl Parser {
    //private
    fn peek(&self) -> &Token {
        return &self.tokens[self.pos];
    }

    //нет проверки за выход на лимит, надо сделать грамотную обвязку вокруг Eof
    fn advance(&mut self) -> &Token {
        let out = &self.tokens[self.pos];
        self.pos += 1;
        out
    }

    fn expect(&mut self, expect: &Token) -> Result<(), ParserError> {
        if self.peek() == expect {
            self.advance();
            return Ok(());
        } else {
            return Err(ParserError::UnexpectedToken {
                expected: expect.clone(),
                found: self.peek().clone(),
                pos: self.pos,
            });
        }
    }
}
