use crate::{scanner, value::Value};

pub struct Module {
    pub id: usize,
    pub items: Vec<Box<Item>>
}

pub struct Item {
    pub id: usize,
    pub kind: ItemKind,

    // Eventually would be nice to store the tokens for this item in here
}

pub enum ItemKind {
    Assign(Ident, Expr),

    UnaryOp(Operation, Expr),

    BinaryOp(Operation, Expr, Expr),

    
}
