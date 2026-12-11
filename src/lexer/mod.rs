use crate::token::{LexError, Token};

pub struct Lexer {
    ch: Vec<char>,
    index: usize,
}

impl Lexer {
    pub fn new(s: &str) -> Self {
        Self {
            ch: s.chars().collect(),
            index: 0,
        }
    }

    pub fn next_token(&mut self) -> Result<Token, LexError> {
        while self.is_not_end() && matches!(self.ch[self.index], ' ' | '\n' | '\r' | '\t') {
            self.index += 1;
        }

        if self.index >= self.ch.len() {
            return Ok(Token::Eof);
        }

        let c = self.ch[self.index];
        self.index += 1;

        match c {
            //sep
            ':' => Ok(Token::SepColon),
            ',' => Ok(Token::SepComma),
            ';' => Ok(Token::SepSemicolon),
            '(' => Ok(Token::SepLParen),
            ')' => Ok(Token::SepRParen),
            //op
            '+' => Ok(Token::OpPlus),
            '-' => {
                if self.is_not_end() && self.ch[self.index] == '>' {
                    self.index += 1;
                    return Ok(Token::OpArrow);
                } else {
                    return Ok(Token::OpMinus);
                }
            }
            '=' => Ok(Token::OpAssign),
            '*' => Ok(Token::OpMul),
            '/' => Ok(Token::OpDiv),
            //custom data
            '0'..='9' => Ok(Token::Int(self.read_int())),
            c if c.is_ascii_alphabetic() || c == '_' => {
                return Ok(mapping_word(self.read_word()));
            }
            _ => Err(LexError::UnexpectedChar(c, self.index - 1)),
        }
    }

    fn is_not_end(&self) -> bool {
        self.index < self.ch.len()
    }

    fn read_int(&mut self) -> i64 {
        let mut out = self.ch[self.index - 1].to_digit(10).unwrap() as i64;

        while self.is_not_end() {
            if let Some(digit) = self.ch[self.index].to_digit(10) {
                out = out * 10 + digit as i64;
                self.index += 1;
            } else {
                break;
            }
        }

        out
    }

    fn read_word(&mut self) -> String {
        let mut out = String::new();
        out.push(self.ch[self.index - 1]);
        while self.is_not_end()
            && matches!(self.ch[self.index],'a'..='z' | 'A'..='Z' | '0'..='9' | '_')
        {
            out.push(self.ch[self.index]);
            self.index += 1;
        }
        out
    }
}

fn mapping_word(out: String) -> Token {
    match out.as_str() {
        "in" => Token::KwIn,
        "state" => Token::KwState,
        "run" => Token::KwRun,
        "out" => Token::KwOut,
        "let" => Token::KwLet,
        "i8" => Token::KwI8,
        "i16" => Token::KwI16,
        "i32" => Token::KwI32,
        "u8" => Token::KwU8,
        "u16" => Token::KwU16,
        "u32" => Token::KwU32,
        _ => Token::Ident(out),
    }
}

#[cfg(test)]
mod tests;
