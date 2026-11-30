use super::common::Position;
use core::fmt::Write;

use alloc::string::String;
use strum::AsRefStr;

#[derive(AsRefStr)]
pub enum ErrorKind {
    BaseException,

    SyntaxError,
    TypeError,
    AttributeError,
    ValueError,
    NameError,

    RuntimeError,
    ZeroDivisionError,
}

pub struct Error {
    pub kind: ErrorKind,
    pub message: String,
    pub position: Position,
}

impl Error {
    pub fn new(kind: ErrorKind, position: Position, message: String) -> Self {
        Error {
            kind,
            position,
            message,
        }
    }

    pub fn throw(&self) -> Result<(), core::fmt::Error> {
        uefi::system::with_stderr(|stderr| -> Result<(), core::fmt::Error> {
            core::writeln!(
                stderr,
                "{} @ {}\n    - {}",
                self.kind.as_ref(),
                self.position,
                self.message,
            )
        })
    }
}
