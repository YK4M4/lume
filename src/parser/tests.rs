use crate::token::Token;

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

fn field(name: &str, ty: Type, init: Option<Expr>) -> Field {
    Field {
        name: name.into(),
        ty,
        init,
    }
}

fn parse_expr(s: &str) -> Result<Expr, ParserError> {
    let mut p = Parser::new(s).unwrap();
    p.parse_expr()
}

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

fn parse_field_ok(src: &str) -> Field {
    let mut p = Parser::new(src).unwrap();
    let o = p.parse_field().unwrap();
    assert_eq!(p.peek(), &Token::Eof);
    o
}

fn parse_field_err(src: &str) -> ParserError {
    let mut p = Parser::new(src).unwrap();
    p.parse_field().unwrap_err()
}

fn parse_stmt_ok(src: &str) -> Stmt {
    let mut p = Parser::new(src).unwrap();
    let o = p.parse_stmt().unwrap();
    assert_eq!(p.peek(), &Token::Eof);
    o
}

fn parse_stmt_err(src: &str) -> ParserError {
    let mut p = Parser::new(src).unwrap();
    p.parse_stmt().unwrap_err()
}

fn parse_script_ok(src: &str) -> Script {
    let mut p = Parser::new(src).unwrap();
    let o = p.parse_script().unwrap();
    assert_eq!(p.peek(), &Token::Eof);
    o
}

fn stmt_assign(src: &str, e: Expr) -> Stmt {
    Stmt::Assign {
        target: src.into(),
        value: e,
    }
}

//test primary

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
        bin(int(1), Token::OpMul, bin(int(500), Token::OpDiv, int(200)))
    )
}

//test parse field

#[test]
fn parse_field_test_1() {
    assert_eq!(parse_field_ok("x :i32;"), field("x", Type::I32, None))
}

#[test]
fn parse_field_test_2() {
    assert_eq!(
        parse_field_ok("az:u8 = 5000-15*5;"),
        field(
            "az",
            Type::U8,
            Some(bin(
                int(5000),
                Token::OpMinus,
                bin(int(15), Token::OpMul, int(5))
            ))
        )
    )
}

#[test]
fn parse_field_test_3() {
    assert_eq!(
        parse_field_err("x:i32 = 5+"),
        ParserError::UnexpectedToken {
            expected: Token::Int(0),
            found: Token::Eof,
            pos: 6
        }
    )
}

//parse stmt test

#[test]
fn parse_stmt_test_1_assign() {
    assert_eq!(
        parse_stmt_ok("x = 16 / 2;"),
        Stmt::Assign {
            target: "x".into(),
            value: bin(int(16), Token::OpDiv, int(2))
        }
    )
}

#[test]
fn parse_stmt_test_2_out() {
    assert_eq!(
        parse_stmt_ok("->(x,a,az);"),
        Stmt::Out(vec![ident("x"), ident("a"), ident("az")])
    )
}

#[test]
fn parse_stmt_test_3_err() {
    assert_eq!(
        parse_stmt_err("-> a;"),
        ParserError::UnexpectedToken {
            expected: Token::SepLParen,
            found: Token::Ident("a".into()),
            pos: 1
        }
    )
}

//parse script test

#[test]
fn parse_script_test_1() {
    let src = r#"
in:
    speed_1:i32;
    speed_2:i32;
state:
    avg_speed:i32 = 0;
out:
    data_board_speed:i32;
    avg_speed_out:i32;
run:
    speed_1 = speed_1 + speed_2;
    avg_speed_out = (avg_speed + speed_1) / 2;
    -> (speed_1, avg_speed_out);
        "#;

    let p = parse_script_ok(src);

    assert_eq!(
        p.in_fields,
        vec![
            field("speed_1", Type::I32, None),
            field("speed_2", Type::I32, None)
        ]
    );

    assert_eq!(
        p.state_fields,
        vec![field("avg_speed", Type::I32, Some(int(0)))]
    );

    assert_eq!(
        p.out_fields,
        vec![
            field("data_board_speed", Type::I32, None),
            field("avg_speed_out", Type::I32, None)
        ]
    );

    assert_eq!(
        p.run_block,
        vec![
            stmt_assign(
                "speed_1",
                bin(ident("speed_1"), Token::OpPlus, ident("speed_2"))
            ),
            stmt_assign(
                "avg_speed_out",
                bin(
                    bin(ident("avg_speed"), Token::OpPlus, ident("speed_1")),
                    Token::OpDiv,
                    int(2)
                )
            ),
            Stmt::Out(vec![ident("speed_1"), ident("avg_speed_out")])
        ]
    )
}
