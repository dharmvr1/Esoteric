use crate::ast::AST;
use crate::lexer::Lexer;
use crate::token::{Token, TokenType};

pub struct Parser {
    lexer: Lexer,
    pub current_token: Token,
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Self {
        let first = lexer.new_token();
        Parser {
            lexer: lexer,
            current_token: first,
        }
    }

    pub fn factor(&mut self) -> AST {
        /*  factor : INTEGER*/

        let token = self.current_token.clone();
        // println!("from factor {:?}", token);
        if token.token_kind == TokenType::PLUS {
            self.eat(TokenType::PLUS);
            return AST::UnaryOp(crate::ast::UnaryOp::PLUS, Box::from(self.factor()));
        }
        if token.token_kind == TokenType::SUB {
            self.eat(TokenType::SUB);
            return AST::UnaryOp(crate::ast::UnaryOp::SUB, Box::from(self.factor()));
        }

        if token.token_kind == TokenType::INTEGER {
            // println!("from integer in factor  {:?}", self.current_token);
            self.eat(TokenType::INTEGER);
            
            let value = token.token_val.unwrap();
            return AST::NUM(value);
        } else if token.token_kind == TokenType::LPAREN {
            self.eat(TokenType::LPAREN);
            let result = self.epxr();
            self.eat(TokenType::RPAREN);
            result
        } else {
            let res = self.variable();

            res
        }
    }

    pub fn term(&mut self) -> AST {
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
            // println!("{:?}", self.current_token)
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
        // println!(" from expr {:?}", self.current_token.token_kind);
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

    pub fn compound_statement(&mut self) -> AST {
        self.eat(TokenType::BEGIN);
        let node = self.statement_list();
        self.eat(TokenType::END);
        let node =AST::COMPOUND(node);
        println!("from compound  {:?}",node);
        node
    }

    pub fn statement_list(&mut self) -> Vec<AST> {
        let mut statements = Vec::new();
        statements.push(self.statement());

        while self.current_token.token_kind == TokenType::SEMI {
            self.eat(TokenType::SEMI);
            statements.push(self.statement());
        }

        if let TokenType::ID(_) = self.current_token.token_kind {
            panic!("Unexpected identifier in statement_list")
        }
        // println!(" from statement_list {:?}", statements);
        statements
    }

    pub fn statement(&mut self) -> AST {
        let token_type = &self.current_token.token_kind;
        // println!("from statement {:?}", self.current_token);
        match token_type {
            TokenType::BEGIN => self.compound_statement(),
            TokenType::ID(_) => self.assign(),
            _ => self.empty(),
        }
    }

    pub fn program(&mut self) -> AST {
        let node = self.compound_statement();
        // println!("from program {:?}", self.current_token);
        self.eat(TokenType::DOT);
        // println!("from program{:?}" ,node);
        return node;
    }

    pub fn variable(&mut self) -> AST {
        let token = &self.current_token;
        if let TokenType::ID(s) = &token.token_kind {
            let node = AST::VAR(s.clone());
            self.eat(TokenType::ID(s.clone()));
            return node;
        } else {
            panic!("this is not varaible")
        }
    }

    pub fn assign(&mut self) -> AST {
        let left = self.variable();
        if let AST::VAR(s) = left {
            let _token_kind = &self.current_token.token_kind;
            self.eat(TokenType::ASSIGN);
            let right = self.epxr();

            return AST::ASSIGN {
                name: s,
                expr: Box::from(right),
            };
        } else {
            panic!("variable not set")
        }
    }

    pub fn empty(&mut self) -> AST {
        AST::NOOP
    }
}
