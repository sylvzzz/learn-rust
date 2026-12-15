//! module03/ex01 — protocol

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerMessage {
    Ok(String),
    Err {
        code: String,
        reason: String,
    },
    Evt {
        scope: String,
        kind: String,
        args: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtoError {
    EmptyLine,
    UnknownPrefix(String),
    MissingField(&'static str),
}

impl fmt::Display for ProtoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl std::error::Error for ProtoError {}

pub fn parse_line(line: &str) -> Result<ServerMessage, ProtoError> {
    todo!()
}

impl ServerMessage {
    /// The wire line, without the trailing newline.
    pub fn to_line(&self) -> String {
        todo!()
    }
}
