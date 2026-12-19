use super::*;

//additional fn
fn int(n: i64) -> Expr {
    Expr::Int(n)
}

fn ident(s: &str) -> Expr {
    Expr::Ident(s.to_string())
}

fn bin(l: Expr, op: Token, r: Expr) -> Expr {
    Expr::Binary {
        left: Box::new(l),
        op,
        right: Box::new(r),
    }
}

fn parse_expr(s: &str) -> Result<Expr, ParserError> {
    let mut p = Parser::new(s).unwrap();
    p.parse_expr()
}

//test primary
fn parse_primary_ok(src: &str) -> Expr {
    let mut p = Parser::new(src).unwrap();
    let e = p.parse_primary().unwrap();
    assert_eq!(p.peek(), &Token::Eof);
    e
}

fn parse_primary_err(src: &str) -> ParserError {
    let mut p = Parser::new(src).unwrap();
    p.parse_primary().unwrap_err()
}

#[test]
fn parse_primary_test_1() {
    assert_eq!(parse_primary_ok("1"), Expr::Int(1))
}

#[test]
fn parse_primary_test_2() {
    assert_eq!(parse_primary_ok("300301"), Expr::Int(300301))
}

/*#[test]
fn parse_primary_test_3() {
    assert_eq!(parse_primary("-100"), Expr::Int(-100))
}*/

#[test]
fn parse_primary_test_4() {
    assert_eq!(parse_primary_ok("src"), Expr::Ident("src".into()))
}

#[test]
fn parse_primary_test_5() {
    assert_eq!(parse_primary_ok("(1)"), Expr::Int(1))
}

#[test]
fn parse_primary_test_6() {
    assert_eq!(parse_primary_ok("((((5))))"), Expr::Int(5))
}

#[test]
fn parse_primary_test_7() {
    assert_eq!(
        parse_primary_err(""),
        ParserError::UnexpectedToken {
            expected: Token::Int(0),
            found: Token::Eof,
            pos: 0
        }
    )
}

#[test]
fn parse_primary_test_8() {
    assert_eq!(
        parse_primary_err("+"),
        ParserError::UnexpectedToken {
            expected: Token::Int(0),
            found: Token::OpPlus,
            pos: 0
        }
    )
}

//test term

fn parse_term_ok(src: &str) -> Expr {
    let mut p = Parser::new(src).unwrap();
    let e = p.parse_term().unwrap();
    assert_eq!(p.peek(), &Token::Eof);
    e
}
fn parse_term_err(src: &str) -> ParserError {
    let mut p = Parser::new(src).unwrap();
    p.parse_term().unwrap_err()
}

#[test]
fn parse_term_test_1() {
    assert_eq!(
        parse_term_ok("1 * 1"),
        Expr::Binary {
            left: Box::new(int(1)),
            op: Token::OpMul,
            right: Box::new(int(1))
        }
    )
}

#[test]
fn parse_term_test_2() {
    assert_eq!(
        parse_term_ok("1 / 10"),
        Expr::Binary {
            left: Box::new(int(1)),
            op: Token::OpDiv,
            right: Box::new(int(10))
        }
    )
}

#[test]
fn parse_term_test_3() {
    assert_eq!(
        parse_term_ok("1 * (500 /200)"),
        Expr::Binary {
            left: Box::new(int(1)),
            op: Token::OpMul,
            right: Box::new(Expr::Binary {
                left: Box::new(int(500)),
                op: Token::OpDiv,
                right: Box::new(int(200))
            })
        }
    )
}
