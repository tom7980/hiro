use crate::{block, scanner};

struct Parser<'src> {
    lexer: scanner::Scanner<'src>,
    block: block::Block
}
