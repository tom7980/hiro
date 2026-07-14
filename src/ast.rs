use crate::intern;

pub struct AstId(u32);

impl From<u32> for AstId {
    fn from(value: u32) -> Self {
        AstId(value)
    }
}

impl From<AstId> for u32 {
    fn from(value: AstId) -> Self {
        value.0
    }
}

pub struct Ident {
    pub name: intern::StringId,
}

pub struct Module {
    pub id: AstId,
    pub items: Vec<Box<Item>>
}

pub struct Item {
    pub id: AstId,
    pub kind: ItemKind,
}

pub enum ItemKind {
    Fn(Box<Function>),

    Class(Box<Class>),

    
}

pub struct Class {
    pub id: AstId,
    pub methods: Vec<Item>,
    pub feilds: Vec<Field>
}

pub struct Field {
    pub id: AstId,
    pub name: Ident,
    // Add types eventually
}

pub struct Function {
    pub id: AstId,
    pub args: Option<Vec<Arg>>,
    pub body: Option<Box<Block>>,
}

pub struct Arg {
    pub id: AstId,
    pub name: intern::StringId,
    // Types
}

pub struct Block {
    pub id: AstId,
    pub stmts: Vec<Stmt>
}

pub struct Stmt {
    pub id: AstId,
    pub kind: StmtKind
}

pub enum StmtKind {
    Let(Box<Variable>),

    Item(Box<Item>),

    Expr(Box<Expr>),
}

pub struct Variable {
    pub id: AstId,
    pub name: Ident,
    pub kind: VariKind
}

pub enum VariKind {
    Declare,
    Assign(Box<Expr>)
}

pub struct Expr {
    pub id: AstId,
    pub kind: ExprKind
}

pub enum ExprKind {
    UnaryOp(UnaryOp, Box<Expr>),

    BinaryOp(BinOp, Box<Expr>, Box<Expr>),

    Literal(Box<Lit>),

    Assign(Box<Expr>, Box<Expr>),

    If(Box<Expr>, Box<Block>, Option<Box<Expr>>),

    While(Box<Expr>, Box<Block>),

    Block(Box<Block>),

}

pub enum UnaryOp {
    Neg,
    Not
}

pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Gt,
    Less,
    GtEq,
    LessEq,
    Or,
    And,
    Xor
}

pub struct Lit {
    pub id: AstId,
    pub kind: LitKind
}

pub enum LitKind {
    Int(u64),
    Float(f64),
    String(intern::StringId),
    Bool(bool),
}
