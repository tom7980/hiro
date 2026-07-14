use std::{iter::Peekable, str::CharIndices};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenType {
    TokenEof,
    TokenUnknown,
    // Single Char Token
    TokenPlus,
    TokenNeg,
    TokenStar,
    TokenEq,
    TokenFwdSlash,
    TokenBackSlash,
    TokenExclamation,
    TokenQuestion,
    TokenDot,
    TokenAmp,
    TokenPercent,
    TokenUnderscore,
    TokenPipe,
    TokenComma,
    TokenColon,
    TokenSemi,
    TokenPound,
    TokenDoubleQuote,
    TokenSingleQuote,
    TokenRParen,
    TokenLParen,
    TokenRSquare,
    TokenLSquare,
    TokenRCurly,
    TokenLCurly,
    TokenLess,
    TokenGreater,
    
    // Double Char Tokens
    TokenLessEq, // <=
    TokenGreaterEq, // >=
    TokenNotEq, // !=
    TokenDblEq, // ==
    TokenArrow, // =>
    TokenThinArrow, // ->

    // Named Tokens
    TokenLet,
    TokenFn,
    TokenTyp,

    // Default Tokens
    TokenIdent,
    TokenLiteral { kind: LiteralKind }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiteralKind {
    Int,
    Float,
    Bool,
    String,
    Invalid
}

pub struct Token<'src> {
    pub lexeme: &'src str,
    pub typ: TokenType,
    pub line: usize,
    length: usize
}

impl<'src> Token<'src> {
    pub fn new(typ: TokenType, lexeme: &'src str, line: usize, length: usize) -> Token<'src> {
        Token {
            lexeme,
            typ,
            line,
            length            
        }
    }
}

pub struct Scanner<'src> {
    src: &'src str,
    cursor: Peekable<CharIndices<'src>>,
    line: usize
}

impl<'src> Scanner<'src> {
    pub fn new(input: &'src str) -> Scanner<'src> {
        Scanner {
            src: input,
            cursor: input.char_indices().peekable(),
            line: 1
        }
    }
    
    // Safety only call this with correct indicies, ensure length doesn't exceed the boundaries of the string
    fn get_token_lexeme(&self, pos: usize, end: usize) -> &'src str {
        unsafe { self.src.get_unchecked(pos..end) }
    }

    fn expect(&mut self, expected: char) -> bool {
        match self.cursor.peek() {
            Some((_, c)) if *c == expected => {
                self.cursor.next();
                true
            }
            _ => false
        }
    }

    fn take_while(&mut self, mut pred: impl FnMut(char) -> bool) {
        while let Some((_, c)) = self.cursor.peek() {
            if pred(*c) {
                self.cursor.next();
            } else {
                break;
            }
        }
    }

    fn get_number(&mut self) -> TokenType {
        let mut seen_decimal = false;
        while let Some((_, cur_char)) = self.cursor.peek() {
            match cur_char {
                '.' => {
                    self.cursor.next();
                    if seen_decimal {
                        return TokenType::TokenLiteral { kind: LiteralKind::Invalid }
                    }
                    seen_decimal = true;
                    continue;
                }
                c @ '0'..='9' => {
                    self.cursor.next();
                }
                _ => {
                    break;
                }
            }
        }
        if seen_decimal {
            TokenType::TokenLiteral { kind: LiteralKind::Float }
        } else {
            TokenType::TokenLiteral { kind: LiteralKind::Int }
        } 
    }

    fn get_ident(&mut self) -> TokenType {
        self.take_while(|c| c.is_alphanumeric() || c == '_');

        TokenType::TokenIdent
    }

    pub fn token(&mut self) -> Token<'src> {
        macro_rules! generate_expects {
            ($default:expr, $($val:expr, $type:expr), *) => {{
                if let Some((_, c)) = self.cursor.peek() {
                    match c {
                        $($val => {
                            self.cursor.next();
                            $type
                        })*
                        _ => $default
                    }
                } else {
                    $default
                }
            }};
        }

        
        let Some((mut pos, mut first_char)) = self.cursor.next() else {
            return Token::new(TokenType::TokenEof, "", self.line, 0);
        };

        if first_char.is_whitespace() {
            if first_char == '\n' { self.line += 1; }
            while let Some((_, new_char)) = self.cursor.peek() {
                if new_char.is_whitespace() {
                    if *new_char == '\n'{
                        self.line += 1;
                    }
                    self.cursor.next();
                } else {
                    let Some((cur_pos, cur_char)) = self.cursor.next() else {
                        return Token::new(TokenType::TokenEof, "", self.line, 0);
                    };
                    first_char = cur_char;
                    pos = cur_pos;
                    break;
                }
            }
        }

        let mut token_type = match first_char {
            '+' => TokenType::TokenPlus,
            '-' => generate_expects!(TokenType::TokenNeg, '>', TokenType::TokenThinArrow),
            '=' => generate_expects!(TokenType::TokenEq, '=', TokenType::TokenDblEq, '>', TokenType::TokenArrow),
            '*' => TokenType::TokenStar,
            '/' => TokenType::TokenFwdSlash,
            ';' => TokenType::TokenSemi,
            ':' => TokenType::TokenColon,
            '(' => TokenType::TokenLParen,
            ')' => TokenType::TokenRParen,
            '[' => TokenType::TokenLSquare,
            ']' => TokenType::TokenRSquare,
            '{' => TokenType::TokenLCurly,
            '}' => TokenType::TokenRCurly,
            '?' => TokenType::TokenQuestion,
            ',' => TokenType::TokenComma,
            '.' => TokenType::TokenDot,
            '|' => TokenType::TokenPipe,
            '"' => TokenType::TokenDoubleQuote,
            '\'' => TokenType::TokenSingleQuote,
            '\\' => TokenType::TokenBackSlash,
            '%' => TokenType::TokenPercent,
            
            '<' => match self.expect('=') {
                true => TokenType::TokenLessEq,
                false => TokenType::TokenLess
            }

            '>' => match self.expect('=') {
                true => TokenType::TokenGreaterEq,
                false => TokenType::TokenGreater
            }

            '#' => TokenType::TokenPound,
            '!' => match self.expect('=') {
                true => TokenType::TokenNotEq,
                false => TokenType::TokenExclamation
            }

            '&' => TokenType::TokenAmp,
            '_' => {
                match self.cursor.peek() {
                    Some((_, c)) if c.is_alphabetic() => self.get_ident(),
                    _ => TokenType::TokenUnderscore
                }
            }

            _c @ '0' ..= '9' => self.get_number(), // Do other number types too

            c if c.is_alphabetic() => self.get_ident(),

            _ => TokenType::TokenUnknown
        };

        // Peek next char position to get the exclusive top position for this tokens range
        let end_pos = match self.cursor.peek() {
            Some((pos, _)) => *pos,
            None => self.src.len()
        };

        let lexeme = self.get_token_lexeme(pos, end_pos);

        // Keyword & boolean matching
        if token_type == TokenType::TokenIdent {
            match lexeme {
                "let" => token_type = TokenType::TokenLet,
                "fn" => token_type = TokenType::TokenFn,
                "type" => token_type = TokenType::TokenTyp,
                "true" => token_type = TokenType::TokenLiteral { kind: LiteralKind::Bool },
                "false" => token_type = TokenType::TokenLiteral { kind: LiteralKind::Bool },
                _ => ()
            }
        }

        Token::new(token_type, lexeme, self.line, end_pos - pos)
    }
}

impl<'src> Iterator for Scanner<'src> {
    type Item = Token<'src>;

    fn next(&mut self) -> Option<Self::Item> {
        let token = self.token();
        if token.typ != TokenType::TokenEof { Some(token) } else { None }
    }
}
