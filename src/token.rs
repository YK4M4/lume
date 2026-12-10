#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    //key words
    KwIn,
    KwState,
    KwRun,
    KwOut,
    KwLet,
    KwI8,
    KwI16,
    KwI32,
    KwU8,
    KwU16,
    KwU32,
    Ident(String),
    Int(i64),

    //delimiters
    SepColon,
    SepComma,
    SepSemicolon,
    SepLParen,
    SepRParen,
    //operators
    OpPlus,
    OpMinus,
    OpArrow,
    OpAssign,
    OpMul,
    OpDiv,

    Eof,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum LexError {
    UnexpectedChar(char, usize),
}
