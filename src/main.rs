mod ast;
mod lexer;
mod parser;
mod token;

use lexer::Lexer;
use parser::Parser;

fn main() {
    let text = " + 3".to_string();
    let lexer = Lexer::new(text);
    let mut parser = Parser::new(lexer);
    let result = parser.epxr();
    println!("{:?}", result);
    let new_res = result.eval(&result);
    println!("{:?}", new_res);
    // println!("{:?}", result);
}
