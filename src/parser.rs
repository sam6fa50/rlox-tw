use crate::ast;
use crate::token::Token;

#[derive(Debug)]
enum ParseError {
    InvalidStmt,
}

#[derive(Debug)]
struct ParseResult {
    statements: Vec<ast::Stmt>,
}

#[derive(Debug)]
struct Parser {
    tokens: Vec<Token>,
    start: usize,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            start: 0,
            current: 0,
        }
    }

    pub fn parse(&mut self) -> Vec<ParseResult> {
        return vec![];
    }
}
