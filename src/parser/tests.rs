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
#[test]
fn prime_1() {
    let mut l = Parser::new("1").unwrap();
    assert_eq!(l.parse_primary().unwrap(), int(1));
}
