mod diagnostics;
mod format;
mod frame;
mod place;
mod protocol;
mod server;
mod yaml;

use std::io::{BufRead, Write};

#[derive(Debug, PartialEq, Eq)]
pub enum Start {
    Serve,
    Help,
}

pub fn start(_arguments: &[String]) -> Result<Start, String> {
    Ok(Start::Help)
}

pub fn serve(_input: &mut impl BufRead, _output: &mut impl Write, _log: &mut impl Write) -> u8 {
    0
}

#[cfg(test)]
mod tests;
