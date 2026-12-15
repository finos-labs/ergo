use serde_json::Value;
use std::io::{self, BufRead, Write};

#[derive(Debug, PartialEq, Eq)]
pub enum Frame {
    Body(Vec<u8>),
    NoLength,
    End,
}

pub fn read(_reader: &mut impl BufRead) -> io::Result<Frame> {
    Ok(Frame::End)
}

pub fn write(_writer: &mut impl Write, _message: &Value) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests;
