mod vm;
mod value;
mod block;
mod opcode;
mod scanner;
// mod parser;
// mod ast;
mod intern;

fn main() {
    let source = "x = 10.8.; 28; let b = 24; 10 <= 9;(bottle=87)???\n\n&&bro<peter;10+92; d => 90; _hello _ hello_";

    let lexer = scanner::Scanner::new(source); 

    for token in lexer {
        println!("{:?} - {:?} - line: {}", token.typ, token.lexeme, token.line);
    }

    let mut interner = intern::Interner::with_capacity(256);

    let one = interner.intern("test");
    let two = interner.intern("test");

    println!("{} - {}", one, two);
}

