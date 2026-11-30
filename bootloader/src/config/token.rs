use super::common::Position;
use alloc::fmt;
use strum::AsRefStr;

#[derive(Debug, AsRefStr, PartialEq, Eq, Clone, Copy)]
pub enum TokenKind {
    KwTrue,  // represents boolean true
    KwFalse, // represents boolean false
    KwNull,  // represents no value
    KwEmpty, // represents empty value
    KwIf,    // if statement
    KwElse,  // else statement

    KwLoop,  // loop statement (for + while)
    KwFrom,  // looping on elements from an iterable
    KwWhile, // looping with a condition
    KwSkip,  // skip current iteration and move on to the next one in loops
    KwBreak, // break the loop

    KwAnd, // and operator
    KwOr,  // or operator
    KwNot, // not operator
    KwIn,  // in operator (membership check)
    KwTo,  // to operator (ranges)
    KwIs,  // is operator (non-strict equality check)

    KwAs,     // aliasing and typecasting
    KwEnd,    // to end the execution of the program
    KwAssert, // to assert something
    KwReturn, // to return value from a function

    KwLet,    // to declare variables
    KwFunc,   // to define a function
    KwClass,  // to define classes
    KwStruct, // to define a structure
    KwConst,  // to declare something constant

    KwTry,     // try to run a block
    KwCatch,   // catch errors of that block
    KwThrow,   // throw errors
    KwFinally, // run this block no matter what

    KwInclude, // import + export (sub)modules
    KwImport,  // import modules
    KwExport,  // export element of module

    Identifier,
    LitNum,
    LitString,

    OpAdd, // +
    OpSub, // -
    OpMul, // *
    OpDiv, // /
    OpMod, // %
    OpPow, // **

    // OpInc, // ++
    // OpDec, // --
    OpBwAnd,  // &
    OpBwOr,   // |
    OpBwNot,  // ~
    OpBwXor,  // ^
    OpLShift, // <<
    OpRShift, // >>

    OpAssign,   // =
    OpPlusEq,   // +=
    OpMinusEq,  // -=
    OpMulEq,    // *=
    OpDivEq,    // /=
    OpModEq,    // %=
    OpPowEq,    // **=
    OpBwAndEq,  // &=
    OpBwOrEq,   // |=
    OpBwXorEq,  // ^=
    OpLShiftEq, // <<=
    OpRShiftEq, // >>=

    OpEquals,  // ==
    OpNotEq,   // !=
    OpLesser,  // <
    OpGreater, // >
    OpLessEq,  // <=

    OpGreaterEq, // >=
    OpAnd,       // &&
    OpOr,        // ||
    OpNot,       // !

    OpTernaryQ, // ?

    Meta,      // @
    Dot,       // .
    Comma,     // ,
    Colon,     // :
    SemiColon, // ;

    LParen,   // (
    RParen,   // )
    LBracket, // [
    RBracket, // ]
    LBrace,   // {
    RBrace,   // }
    LFormat,  // ${
    RFormat,  // }

    Arrow,    // ->
    FatArrow, // =>

    #[allow(clippy::upper_case_acronyms)]
    EOF, // End Of File
}

pub struct Token<'token> {
    pub kind: TokenKind,
    pub position: Position,
    pub value: &'token [u8],
}

impl<'token> Token<'token> {
    #[inline]
    pub fn new(kind: TokenKind, position: Position, value: &'token [u8]) -> Self {
        Token {
            kind,
            position,
            value,
        }
    }
}

impl fmt::Display for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        core::write!(
            f,
            "{} @ {:?} - {}",
            self.position,
            self.kind,
            core::str::from_utf8(self.value).unwrap_or("<invalid-utf8>")
        )
    }
}

impl fmt::Debug for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Token")
            .field("kind", &self.kind)
            .field("position", &self.position)
            .field(
                "value",
                &core::str::from_utf8(self.value).unwrap_or("<invalid-utf8>"),
            )
            .finish()
    }
}
