use std::string::Chars;

struct Scanner<'a> {
    source: Chars<'a>,
    position: usize,
    start: usize,
    line: usize
}

struct Token {
    lexeme: String,
    line: usize,
    start: usize
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Scanner<'a> {
        Scanner {
            source: source.chars(),
            position: 0,
            start: 0,
            line: 1
        }
    }

    pub fn token(&mut self) -> Token {
        if let Some(char) = self.source.next() {
            
        }
    }
}
