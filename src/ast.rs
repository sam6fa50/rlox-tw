use crate::token::Token;

#[derive(Debug, Clone)]
enum Expr {
    Assignment(Token, Box<Expr>),
    Ternary(Box<Expr>, Box<Expr>, Box<Expr>),
    Grouping(Box<Expr>),
    Binary(Operator, Box<Expr>, Box<Expr>),
    Logical(Operator, Box<Expr>, Box<Expr>),
    Unary(Operator, Box<Expr>),
    Literal(LiteralType),
    Variable(Token),
}

#[derive(Debug, Clone)]
enum LiteralType {
    Number(f64),
    String(String),
    Bool(bool),
    Nil,
}

#[derive(Debug, Clone)]
enum Operator {
    MINUS,
    PLUS,
    SLASH,
    STAR,
    AND,
    OR,
}

#[derive(Debug, Clone)]
pub(crate) enum Stmt {
    Block(Vec<Stmt>),
    Expression(Expr),
    If(Expr, Box<Stmt>, Box<Stmt>),
    Print(Expr),
    Var(Token, Expr),
    While(Expr, Box<Stmt>),
}
