use super::*;
use crate::token::{LexError, Token};

//sep
#[test]
fn sep_colon() {
    assert_eq!(Ok(Token::SepColon), Lexer::new(":").next_token());
}

#[test]
fn sep_comma() {
    assert_eq!(Ok(Token::SepComma), Lexer::new(",").next_token())
}

#[test]
fn sep_semicolon() {
    assert_eq!(Ok(Token::SepSemicolon), Lexer::new(";").next_token())
}

#[test]
fn sep_lparen() {
    assert_eq!(Ok(Token::SepLParen), Lexer::new("(").next_token())
}

#[test]
fn sep_rparen() {
    assert_eq!(Ok(Token::SepRParen), Lexer::new(")").next_token())
}

//op
#[test]
fn op_plus() {
    assert_eq!(Ok(Token::OpPlus), Lexer::new("+").next_token())
}

#[test]
fn op_minus() {
    assert_eq!(Ok(Token::OpMinus), Lexer::new("-").next_token())
}

#[test]
fn op_arrow() {
    assert_eq!(Ok(Token::OpArrow), Lexer::new("->").next_token())
}

#[test]
fn op_assign() {
    assert_eq!(Ok(Token::OpAssign), Lexer::new("=").next_token())
}

#[test]
fn op_mul() {
    assert_eq!(Ok(Token::OpMul), Lexer::new("*").next_token())
}

#[test]
fn op_div() {
    assert_eq!(Ok(Token::OpDiv), Lexer::new("/").next_token())
}

//custom data

#[test]
fn digit_1() {
    assert_eq!(Ok(Token::Int(0)), Lexer::new("0").next_token())
}

#[test]
fn digit_2() {
    assert_eq!(Ok(Token::Int(9)), Lexer::new("9").next_token())
}

#[test]
fn digit_3() {
    assert_eq!(Ok(Token::Int(5)), Lexer::new("5").next_token())
}

#[test]
fn num_1() {
    assert_eq!(Ok(Token::Int(10)), Lexer::new("10").next_token())
}

// #[test]
// fn num_2() {
//     assert_eq!(Ok(Token::Int(-32)), Lexer::new("-32").next_token())
// }

#[test]
fn num_3() {
    assert_eq!(Ok(Token::Int(32143)), Lexer::new("32143").next_token())
}

#[test]
fn char_1() {
    assert_eq!(Ok(Token::Ident("s".into())), Lexer::new("s").next_token())
}

#[test]
fn char_2() {
    assert_eq!(Ok(Token::Ident("W".into())), Lexer::new("W").next_token())
}

#[test]
fn char_3() {
    assert_eq!(Ok(Token::Ident("_".into())), Lexer::new("_").next_token())
}

#[test]
fn non_ascii_char() {
    assert_eq!(
        Err(LexError::UnexpectedChar('в', 0)),
        Lexer::new("в").next_token()
    )
}

//big test

#[test]
fn ref_code_1() {
    let s = String::from(
        "in:\ninput:i32;\nstate:\nsum:i32 = 0;\nout:\nsum:i32\nrun:\nsum = sum + input;\n",
    );
    let ref_tokens: Vec<Token> = vec![
        Token::KwIn,
        Token::SepColon,
        Token::Ident("input".into()),
        Token::SepColon,
        Token::KwI32,
        Token::SepSemicolon,
        Token::KwState,
        Token::SepColon,
        Token::Ident("sum".into()),
        Token::SepColon,
        Token::KwI32,
        Token::OpAssign,
        Token::Int(0),
        Token::SepSemicolon,
        Token::KwOut,
        Token::SepColon,
        Token::Ident("sum".into()),
        Token::SepColon,
        Token::KwI32,
        Token::KwRun,
        Token::SepColon,
        Token::Ident("sum".into()),
        Token::OpAssign,
        Token::Ident("sum".into()),
        Token::OpPlus,
        Token::Ident("input".into()),
        Token::SepSemicolon,
        Token::Eof,
    ];

    let mut a = Lexer::new(&s);
    let mut get_tokens: Vec<Token> = Vec::new();
    loop {
        get_tokens.push(a.next_token().unwrap());
        if get_tokens.last() == Some(&Token::Eof) {
            break;
        }
    }

    assert_eq!(ref_tokens, get_tokens)
}
