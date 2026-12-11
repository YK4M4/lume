use crate::token::Token;

#[derive(Debug, Clone, PartialEq)]
pub struct Script {
    pub in_fields: Vec<Field>,
    pub state_fields: Vec<Field>,
    pub out_fields: Vec<Field>,
    pub run_block: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub init: Option<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    I8,
    I16,
    I32,
    U8,
    U16,
    U32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Assign { target: String, value: Expr },
    Out(Vec<Expr>),
    // Let { name: String, value: Expr },  // пока нет let
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Int(i64),
    Ident(String),
    Binary {
        left: Box<Expr>,
        op: Token,
        right: Box<Expr>,
    },
}
