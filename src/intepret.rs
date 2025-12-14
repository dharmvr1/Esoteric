use std::collections::HashMap;

use crate::ast::AST;
use crate::ast::UnaryOp;
use crate::token::TokenType;
pub struct Interpret {
    pub env: HashMap<String, i32>,
}

impl Interpret {
    pub fn new() -> Self {
        Interpret {
            env: HashMap::new(),
        }
    }

    pub fn eval(&mut self, node: &AST) -> i32 {
        println!("from eval node {:?}", node);
        let result = match node {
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
            AST::NUM(value) => *value,
            AST::UnaryOp(x, v) => match x {
                UnaryOp::PLUS => self.eval(&v),
                UnaryOp::SUB => -self.eval(&v),
            },
            AST::ASSIGN { name, expr } => {
                let val = self.assign(name, expr);
                self.env.insert(name.clone(), val);
                val
            }
            AST::COMPOUND(statements) => {
                for statement in statements {
                    self.eval(statement);
                }
                0
            }
            AST::VAR(s) => self.lookup(s),
            AST::NOOP => 0,
        };
        // println!("{;?}",result);
        result
    }

    pub fn assign(&mut self, name: &str, expr: &AST) -> i32 {
        let value = self.eval(expr);
        self.env.insert(name.to_string(), value);
        value
    }

    pub fn lookup(&mut self, name: &str) -> i32 {
        match self.env.get(name) {
            Some(v) => *v,
            None => panic!("Undefined variable: {}", name),
        }
    }
}
