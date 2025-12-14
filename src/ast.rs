use crate::token::TokenType;

#[derive(Debug, Clone)]
pub enum AST {
    NUM(f64),
    BINOP(Box<AST>, TokenType, Box<AST>),
    UnaryOp(UnaryOp, Box<AST>),
    VAR(String),
    ASSIGN { name: String, expr: Box<AST> },
    COMPOUND(Vec<AST>),
    NOOP,
    PROGRAM,
    BLOCK,
    VARDECL,
    TYPE,
}

#[derive(Debug, Clone, Copy)]
pub enum UnaryOp {
    PLUS,
    SUB,
}
