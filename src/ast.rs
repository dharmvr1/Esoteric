use crate::token::TokenType;

#[derive(Debug, Clone)]
pub enum AST {
    NUM(i32),
    BINOP(Box<AST>, TokenType, Box<AST>),
    UnaryOp(UnaryOp, Box<AST>),
}

#[derive(Debug, Clone)]
pub enum UnaryOp {
    PLUS,
    SUB,
}

impl AST {
    pub fn eval(&self, node: &AST) -> i32 {
        let result = match node {
            AST::NUM(value) => *value,
            AST::UnaryOp(x, v) => match x {
                UnaryOp::PLUS => self.eval(&v),
                UnaryOp::SUB => -self.eval(&v),
            },
            AST::BINOP(left, op, right) => {
                let l = self.eval(&left);
                let r = self.eval(&right);

                match op {
                    TokenType::DIV => l / r,
                    TokenType::MUL => l * r,
                    TokenType::PLUS => l + r,
                    TokenType::SUB => l - r,
                    _ => panic!("invalid operator"),
                }
            }
        };
        result
    }
}
