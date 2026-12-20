use crate::ast::Stmt::Out;
use crate::ast::*;
use crate::lexer::Lexer;
use crate::token::{LexError, Token};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

#[derive(Debug, Clone, PartialEq)]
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
                Ok(expr)
            }
            _ => Err(ParserError::UnexpectedToken {
                expected: Token::Int(0),
                found: a.clone(),
                pos: self.pos - 1,
            }),
        }
    }

    pub fn parse_term(&mut self) -> Result<Expr, ParserError> {
        let mut left = self.parse_primary()?;
        loop {
            if matches!(self.peek(), Token::OpMul | Token::OpDiv) {
                let tk = self.advance().clone();
                let right = self.parse_primary()?;
                left = Expr::Binary {
                    left: Box::new(left),
                    op: tk,
                    right: Box::new(right),
                }
            } else {
                break;
            }
        }

        Ok(left)
    }

    pub fn parse_expr(&mut self) -> Result<Expr, ParserError> {
        let mut left = self.parse_term()?;
        loop {
            if matches!(self.peek(), Token::OpPlus | Token::OpMinus) {
                let tk = self.advance().clone();
                let right = self.parse_term()?;
                left = Expr::Binary {
                    left: Box::new(left),
                    op: tk,
                    right: Box::new(right),
                }
            } else {
                break;
            }
        }
        Ok(left)
    }

    pub fn parse_stmt(&mut self) -> Result<Stmt, ParserError> {
        let tk = self.peek().clone();
        match &tk {
            Token::Ident(s) => {
                self.advance();
                self.expect(&Token::OpAssign)?;
                let expr = self.parse_expr()?;
                self.expect(&Token::SepSemicolon)?;
                Ok(Stmt::Assign {
                    target: s.clone(),
                    value: expr,
                })
            }

            Token::OpArrow => {
                self.advance();
                self.expect(&Token::SepLParen)?;
                let mut args = Vec::new();
                loop {
                    args.push(self.parse_expr()?);
                    if self.peek() != &Token::SepComma {
                        break;
                    } else {
                        self.advance();
                    }
                }
                self.expect(&Token::SepRParen)?;
                self.expect(&Token::SepSemicolon)?;
                Ok(Out(args))
            }

            _ => Err(ParserError::UnexpectedToken {
                expected: Token::Int(0),
                found: tk,
                pos: self.pos,
            }),
        }
    }

    pub fn parse_field(&mut self) -> Result<Field, ParserError> {
        let name: String;
        let tk1 = self.peek();
        if let Token::Ident(nm) = tk1 {
            name = nm.clone();
            self.advance();
        } else {
            return Err(ParserError::UnexpectedToken {
                expected: Token::Ident(String::new()),
                found: tk1.clone(),
                pos: self.pos,
            });
        }

        self.expect(&Token::SepColon)?;
        let ty = match Type::from_token(self.peek()) {
            Some(t) => {
                self.advance();
                t
            }
            None => {
                return Err(ParserError::UnexpectedToken {
                    expected: Token::KwI16,
                    found: self.peek().clone(),
                    pos: self.pos,
                });
            }
        };

        let init = if self.peek() == &Token::OpAssign {
            self.advance();
            Some(self.parse_expr()?)
        } else {
            None
        };

        self.expect(&Token::SepSemicolon)?;

        Ok(Field { name, ty, init })
    }

    pub fn parse_field_list(&mut self) -> Result<Vec<Field>, ParserError> {
        let mut fields: Vec<Field> = Vec::new();
        loop {
            if matches!(self.peek(), &Token::Ident(_)) {
                fields.push(self.parse_field()?);
            } else {
                break;
            }
        }
        Ok(fields)
    }

    pub fn parse_script(&mut self) -> Result<Script, ParserError> {
        self.expect(&Token::KwIn)?;
        self.expect(&Token::SepColon)?;
        let in_fields = self.parse_field_list()?;

        let state_fields = if !self.contains_state() {
            Vec::new()
        } else {
            self.expect(&Token::KwState)?;
            self.expect(&Token::SepColon)?;
            self.parse_field_list()?
        };

        self.expect(&Token::KwOut)?;
        self.expect(&Token::SepColon)?;
        let out_fields = self.parse_field_list()?;

        self.expect(&Token::KwRun)?;
        self.expect(&Token::SepColon)?;
        let mut run_block = Vec::new();
        while self.peek() != &Token::Eof {
            run_block.push(self.parse_stmt()?);
        }

        self.expect(&Token::Eof)?;
        Ok(Script {
            in_fields,
            state_fields,
            out_fields,
            run_block,
        })
    }
}

impl Parser {
    //private
    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::Eof)
    }

    fn advance(&mut self) -> &Token {
        let out = &self.tokens.get(self.pos).unwrap_or(&Token::Eof);
        self.pos += 1;
        out
    }

    fn expect(&mut self, expect: &Token) -> Result<(), ParserError> {
        if self.peek() == expect {
            self.advance();
            Ok(())
        } else {
            Err(ParserError::UnexpectedToken {
                expected: expect.clone(),
                found: self.peek().clone(),
                pos: self.pos,
            })
        }
    }

    fn contains_state(&self) -> bool {
        self.tokens.contains(&Token::KwState)
    }
}

#[cfg(test)]
mod tests;
