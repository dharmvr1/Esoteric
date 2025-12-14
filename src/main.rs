mod ast;
mod intepret;
mod lexer;
mod parser;
mod token;

use std::io;

use lexer::Lexer;
use parser::Parser;

use crate::intepret::Interpret;

fn main() {
    let text = String::from(
        "
 BEGIN
     BEGIN
         number := 2;
         a := number;
         b := 10 * a + 10 * number / 4;
         c := a - - b;
     END;

     x := 11;
 END.
 ",
    );
    // io::stdin()
    //     .read_line(&mut text)
    //     .expect("failed to read input");

    let lexer = Lexer::new(text);
    let mut parser = Parser::new(lexer);
    let result = parser.program();
    let end = parser.current_token;
    assert_eq!(end.token_kind, token::TokenType::EOF);
    // println!("{:?}", result);
    // let new_res = result.eval(&result);
    // println!("{:?}", new_res);
    // println!("{:?}", result);
    println!("AST {:?}", result);
    let mut interpret = Interpret::new();

    let result = interpret.eval(&result);
    println!("env {:?}", interpret.env);
    println!("{}", result);
}
