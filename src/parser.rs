use crate::{scanner, ast, intern};

struct Parser<'src> {
    lexer: scanner::Scanner<'src>,
    module: ast::Module,
    current_id: u32,
    interner: intern::Interner
}
