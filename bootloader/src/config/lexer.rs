use alloc::{borrow::ToOwned, format};

use super::{
    common::Position,
    error,
    token::{Token, TokenKind},
};

pub struct Lexer<'lexer> {
    source: &'lexer [u8],
    position: Position,
    index: usize,
    current: u8,
}

// Main Functions
impl<'lexer> Lexer<'lexer> {
    pub fn new(source: &'lexer [u8]) -> Self {
        Lexer {
            source,
            index: 0,
            position: Position::new(1, 1),
            current: source.first().copied().unwrap_or(0),
        }
    }

    pub fn next_token(&mut self) -> Result<Token<'_>, error::Error> {
        while self.current != 0 {
            if self.current.is_ascii_whitespace() {
                self.advance(1);
            } else if self.current.is_ascii_alphabetic() || self.current == b'_' {
                return self.lex_identifier_or_keyword();
            } else if self.current.is_ascii_digit() {
                return self.lex_number();
            } else if self.current == b'"' {
                return self.lex_string();
            } else if self.current.is_ascii_punctuation() {
                return self.lex_symbol();
            } else {
                return Err(error::Error::new(
                    error::ErrorKind::SyntaxError,
                    self.position,
                    format!("Unexpected character '{}'", self.current as char),
                ));
            }
        }

        Ok(Token::new(TokenKind::EOF, self.position, &[]))
    }
}

// Helper Functions
impl<'lexer> Lexer<'lexer> {
    #[inline]
    fn peek(&mut self, count: usize) -> &[u8] {
        let start = self.index + 1;
        let end = start + count;

        if end > self.source.len() {
            return &[];
        }
        &self.source[start..end]
    }

    #[inline]
    fn advance(&mut self, count: usize) {
        for _ in 0..count {
            self.index += 1;

            if self.index >= self.source.len() {
                self.current = 0;
                break;
            }

            self.current = self.source[self.index];

            if self.current == b'\n' {
                self.position.line += 1;
                self.position.col = 1;
            } else {
                self.position.col += 1;
            }
        }
    }
}

// Lexer Functions
impl<'lexer> Lexer<'lexer> {
    fn lex_identifier_or_keyword(&mut self) -> Result<Token, error::Error> {
        let start_pos = self.position;
        let start_idx = self.index;

        let len = self.source.len();

        while self.index < len {
            let b = self.source[self.index];
            if !(b.is_ascii_alphanumeric() || b == b'_') {
                break;
            }
            self.index += 1;
            self.position.col += 1;
        }
        self.current = self.source[self.index];

        let word = &self.source[start_idx..self.index];
        Ok(Token::new(
            match word {
                b"true" => TokenKind::KwTrue,
                b"false" => TokenKind::KwFalse,
                b"null" => TokenKind::KwNull,
                b"empty" => TokenKind::KwEmpty,
                b"if" => TokenKind::KwIf,
                b"else" => TokenKind::KwElse,

                b"loop" => TokenKind::KwLoop,
                b"from" => TokenKind::KwFrom,
                b"while" => TokenKind::KwWhile,
                b"skip" => TokenKind::KwSkip,
                b"break" => TokenKind::KwBreak,

                b"and" => TokenKind::KwAnd,
                b"or" => TokenKind::KwOr,
                b"not" => TokenKind::KwNot,
                b"in" => TokenKind::KwIn,
                b"to" => TokenKind::KwTo,
                b"is" => TokenKind::KwIs,

                b"as" => TokenKind::KwAs,
                b"end" => TokenKind::KwEnd,
                b"assert" => TokenKind::KwAssert,
                b"return" => TokenKind::KwReturn,

                b"let" => TokenKind::KwLet,
                b"func" => TokenKind::KwFunc,
                b"class" => TokenKind::KwClass,
                b"struct" => TokenKind::KwStruct,
                b"const" => TokenKind::KwConst,

                b"try" => TokenKind::KwTry,
                b"catch" => TokenKind::KwCatch,
                b"throw" => TokenKind::KwThrow,
                b"finally" => TokenKind::KwFinally,

                b"include" => TokenKind::KwInclude,
                b"import" => TokenKind::KwImport,
                b"export" => TokenKind::KwExport,

                _ => TokenKind::Identifier,
            },
            start_pos,
            word,
        ))
    }

    fn lex_number(&mut self) -> Result<Token, error::Error> {
        let start_pos = self.position;
        let start_idx = self.index;
        let len = self.source.len();

        // base of the numeric literal
        let base = if self.current == b'0' && self.index + 1 < len {
            match self.source[self.index + 1] {
                b'b' | b'B' => 2,
                b'o' | b'O' => 8,
                b'x' | b'X' => 16,
                _ => 10,
            }
        } else {
            10
        };

        // Non-Decimal bases
        if base != 10 {
            self.index += 2;
            self.position.col += 2;

            let digits_start = self.index;

            while self.index < len
                && (is_digit_for(base, self.source[self.index]) || self.source[self.index] == b'_')
            {
                self.index += 1;
                self.position.col += 1;
            }

            if self.index == digits_start {
                return Err(error::Error::new(
                    error::ErrorKind::SyntaxError,
                    start_pos,
                    "Invalid numeric literal".to_owned(),
                ));
            }

            return Ok(Token::new(
                TokenKind::LitNum,
                start_pos,
                &self.source[start_idx..self.index],
            ));
        }

        // Decimal base
        while self.index < len {
            let b = self.source[self.index];

            if b.is_ascii_digit() || b == b'_' {
                self.index += 1;
                self.position.col += 1;
            } else {
                break;
            }
        }

        // Floating point numbers
        if self.index < len && self.source[self.index] == b'.' {
            self.index += 1;
            self.position.col += 1;

            while self.index < len {
                let b = self.source[self.index];

                if b.is_ascii_digit() || b == b'_' {
                    self.index += 1;
                    self.position.col += 1;
                } else {
                    break;
                }
            }
        }

        // Exponents
        if self.index < len && matches!(self.source[self.index], b'e' | b'E') {
            self.index += 1;
            self.position.col += 1;

            if self.index < len && matches!(self.source[self.index], b'+' | b'-') {
                self.index += 1;
                self.position.col += 1;
            }

            let exponent_start = self.index;

            while self.index < len {
                let b = self.source[self.index];

                if b.is_ascii_digit() || b == b'_' {
                    self.index += 1;
                    self.position.col += 1;
                } else {
                    break;
                }
            }

            if self.index == exponent_start {
                return Err(error::Error::new(
                    error::ErrorKind::SyntaxError,
                    start_pos,
                    "Invalid Exponent".to_owned(),
                ));
            }
        }

        self.current = self.source[self.index];

        // The Literal
        Ok(Token::new(
            TokenKind::LitNum,
            start_pos,
            &self.source[start_idx..self.index],
        ))
    }

    fn lex_string(&mut self) -> Result<Token, error::Error> {
        let start_pos = self.position;

        // Consume opening double-quotes
        self.index += 1;
        self.position.col += 1;
        self.current = self.source[self.index];

        let start_index = self.index;

        while self.current != 0
            && self.current != b'"'
            && !(self.current == b'$' && self.peek(1) == [b'{'])
        {
            self.advance(1);
        }

        let token = Token::new(
            TokenKind::LitString,
            start_pos,
            &self.source[start_index..self.index],
        );

        // Consume closing double-quotes
        if self.current == b'"' {
            self.advance(1);
        }

        Ok(token)
    }

    fn lex_symbol(&mut self) -> Result<Token, error::Error> {
        let start_pos = self.position;
        let start_index = self.index;

        let b1 = if start_index + 1 < self.source.len() {
            self.source[start_index + 1]
        } else {
            0
        };

        let b2 = if start_index + 2 < self.source.len() {
            self.source[start_index + 2]
        } else {
            0
        };

        let (kind, width) = match (self.current, b1, b2) {
            // Three char operators
            (b'*', b'*', b'=') => (TokenKind::OpPowEq, 3),
            (b'<', b'<', b'=') => (TokenKind::OpLShiftEq, 3),
            (b'>', b'>', b'=') => (TokenKind::OpRShiftEq, 3),

            // Two char operators
            (b'*', b'*', _) => (TokenKind::OpPow, 2),
            (b'<', b'<', _) => (TokenKind::OpLShift, 2),
            (b'>', b'>', _) => (TokenKind::OpRShift, 2),
            (b'+', b'=', _) => (TokenKind::OpPlusEq, 2),
            (b'-', b'=', _) => (TokenKind::OpMinusEq, 2),
            (b'*', b'=', _) => (TokenKind::OpMulEq, 2),
            (b'/', b'=', _) => (TokenKind::OpDivEq, 2),
            (b'%', b'=', _) => (TokenKind::OpModEq, 2),

            (b'&', b'=', _) => (TokenKind::OpBwAndEq, 2),
            (b'|', b'=', _) => (TokenKind::OpBwOrEq, 2),
            (b'^', b'=', _) => (TokenKind::OpBwXorEq, 2),

            (b'=', b'=', _) => (TokenKind::OpEquals, 2),
            (b'!', b'=', _) => (TokenKind::OpNotEq, 2),
            (b'<', b'=', _) => (TokenKind::OpLessEq, 2),
            (b'>', b'=', _) => (TokenKind::OpGreaterEq, 2),

            (b'&', b'&', _) => (TokenKind::OpAnd, 2),
            (b'|', b'|', _) => (TokenKind::OpOr, 2),

            // Two char punctuations
            (b'$', b'{', _) => (TokenKind::LFormat, 2),
            (b'-', b'>', _) => (TokenKind::Arrow, 2),
            (b'=', b'>', _) => (TokenKind::FatArrow, 2),

            // one char operators
            (b'+', _, _) => (TokenKind::OpAdd, 1),
            (b'-', _, _) => (TokenKind::OpSub, 1),
            (b'*', _, _) => (TokenKind::OpMul, 1),
            (b'/', _, _) => (TokenKind::OpDiv, 1),
            (b'%', _, _) => (TokenKind::OpMod, 1),

            (b'&', _, _) => (TokenKind::OpBwAnd, 1),
            (b'|', _, _) => (TokenKind::OpBwOr, 1),
            (b'~', _, _) => (TokenKind::OpBwNot, 1),
            (b'^', _, _) => (TokenKind::OpBwXor, 1),

            (b'=', _, _) => (TokenKind::OpAssign, 1),
            (b'<', _, _) => (TokenKind::OpLesser, 1),
            (b'>', _, _) => (TokenKind::OpGreater, 1),

            (b'!', _, _) => (TokenKind::OpNot, 1),
            (b'?', _, _) => (TokenKind::OpTernaryQ, 1),

            // One char punctuations
            (b',', _, _) => (TokenKind::Comma, 1),
            (b'.', _, _) => (TokenKind::Dot, 1),
            (b':', _, _) => (TokenKind::Colon, 1),
            (b';', _, _) => (TokenKind::SemiColon, 1),
            (b'@', _, _) => (TokenKind::Meta, 1),

            (b'(', _, _) => (TokenKind::LParen, 1),
            (b')', _, _) => (TokenKind::RParen, 1),
            (b'[', _, _) => (TokenKind::LBracket, 1),
            (b']', _, _) => (TokenKind::RBracket, 1),
            (b'{', _, _) => (TokenKind::LBrace, 1),
            (b'}', _, _) => (TokenKind::RBrace, 1),

            _ => {
                return Err(error::Error::new(
                    error::ErrorKind::SyntaxError,
                    start_pos,
                    format!("Unknown symbol: '{}'", self.current as char),
                ));
            }
        };

        self.index = start_index + width;
        self.position.col += width;
        self.current = if self.index < self.source.len() {
            self.source[self.index]
        } else {
            0
        };

        Ok(Token::new(
            kind,
            start_pos,
            &self.source[start_index..self.index],
        ))
    }
}

#[inline]
fn is_digit_for(base: u8, b: u8) -> bool {
    match base {
        2 => matches!(b, b'0'..=b'1'),
        8 => matches!(b, b'0'..=b'7'),
        10 => b.is_ascii_digit(),
        16 => b.is_ascii_hexdigit(),
        _ => matches!(b, b'0'..b'1'),
    }
}
