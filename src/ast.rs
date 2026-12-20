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
    pub init: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
//TODO add fn as_type to convert Type -> Token
pub enum Type {
    I8,
    I16,
    I32,
    U8,
    U16,
    U32,
}

impl Type {
    pub fn size(&self) -> usize {
        match self {
            Type::I8 => 1,
            Type::U8 => 1,
            Type::I16 => 2,
            Type::U16 => 2,
            Type::I32 => 4,
            Type::U32 => 4,
        }
    }

    pub fn from_token(tk: &Token) -> Option<Self> {
        match tk {
            Token::KwI8 => Some(Type::I8),
            Token::KwI16 => Some(Type::I16),
            Token::KwI32 => Some(Type::I32),
            Token::KwU8 => Some(Type::U8),
            Token::KwU16 => Some(Type::U16),
            Token::KwU32 => Some(Type::U32),
            _ => None,
        }
    }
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
