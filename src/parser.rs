use crate::ast::AST;
use crate::lexer::Lexer;
use crate::token::{Token, TokenType};

pub struct Parser {
    lexer: Lexer,
    current_token: Token,
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Self {
        let first = lexer.new_token();
        Parser {
            lexer: lexer,
            current_token: first,
        }
    }

    fn factor(&mut self) -> AST {
        /*  factor : INTEGER*/

        let token = self.current_token.clone();
        println!("from eat{:?}", token);
        if token.token_kind == TokenType::PLUS {
            self.eat(TokenType::PLUS);
            return AST::UnaryOp(crate::ast::UnaryOp::PLUS, Box::from(self.factor()));
        }
        if token.token_kind == TokenType::SUB {
            self.eat(TokenType::SUB);
            return AST::UnaryOp(crate::ast::UnaryOp::SUB, Box::from(self.factor()));
        }

        if token.token_kind == TokenType::INTEGER {
            self.eat(TokenType::INTEGER);
            let value = token.token_val.unwrap();
            return AST::NUM(value);
        } else {
            self.eat(TokenType::LPAREN);
            let result = self.epxr();
            self.eat(TokenType::RPAREN);
            result
        }
    }

    fn term(&mut self) -> AST {
        let mut result = self.factor();

        while self.current_token.token_kind == TokenType::DIV
            || self.current_token.token_kind == TokenType::MUL
        {
            // println!("from term {} ", result);
            let token = &self.current_token;
            if token.token_kind == TokenType::MUL {
                self.eat(TokenType::MUL);
                result = AST::BINOP(Box::from(result), TokenType::MUL, Box::from(self.factor()));
            } else {
                self.eat(TokenType::DIV);
                result = AST::BINOP(Box::from(result), TokenType::DIV, Box::from(self.factor()));
            }
        }
        result
    }

    pub fn eat(&mut self, expected: TokenType) {
        if self.current_token.token_kind == expected {
            println!("{:?}", self.current_token);
            self.current_token = self.lexer.new_token();
        } else {
            panic!("type missmatch")
        }
    }

    pub fn epxr(&mut self) -> AST {
        /*
        Arithmetic expression parser / interpreter.

         calc>  14 + 2 * 3 - 6 / 2
         17

         expr   : term ((PLUS | MINUS) term)*
         term   : factor ((MUL | DIV) factor)*
         factor : INTEGER
         */

        let mut result = self.term();
        // println!(" form expr result {}", result);
        println!(" from expr {:?}", self.current_token.token_kind);
        while self.current_token.token_kind == TokenType::PLUS
            || self.current_token.token_kind == TokenType::SUB
        {
            let op = self.current_token.token_kind.clone();
            if op == TokenType::PLUS {
                self.eat(op);
                result = AST::BINOP(Box::from(result), TokenType::PLUS, Box::from(self.term()));
            } else {
                self.eat(op);
                result = AST::BINOP(Box::from(result), TokenType::SUB, Box::from(self.term()));
            }
        }

        return result;
    }


    
}
