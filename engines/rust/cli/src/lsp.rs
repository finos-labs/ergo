mod colour;
mod completion;
mod diagnostics;
mod format;
mod frame;
mod hover;
mod json;
mod place;
mod protocol;
mod scalar;
mod schema;
mod server;
mod slot;
mod structure;
mod written;

use frame::Frame;
use server::Server;
use std::io::{BufRead, Write};

#[derive(Debug, PartialEq, Eq)]
pub enum Start {
    Serve,
    Help,
}

pub fn start(arguments: &[String]) -> Result<Start, String> {
    let mut start = Start::Serve;
    for argument in arguments {
        match argument.as_str() {
            "--stdio" => {}
            "--help" | "-h" => start = Start::Help,
            other => return Err(format!("lsp takes no argument but --stdio: '{other}'")),
        }
    }
    Ok(start)
}

pub fn serve(input: &mut impl BufRead, output: &mut impl Write, log: &mut impl Write) -> u8 {
    let mut server = Server::new();
    loop {
        let body = match frame::read(input) {
            Ok(Frame::Body(body)) => body,
            Ok(Frame::NoLength) => {
                write_log(
                    log,
                    "ergo lsp: skipped a message without a Content-Length header",
                );
                continue;
            }
            Ok(Frame::End) | Err(_) => return server.code_at_end(),
        };
        let step = server.handle(&body);
        step.logs.iter().for_each(|line| write_log(log, line));
        for reply in &step.replies {
            if frame::write(output, reply).is_err() {
                return server.code_at_end();
            }
        }
        if let Some(code) = step.exit {
            return code;
        }
    }
}

fn write_log(log: &mut impl Write, line: &str) {
    let _ = writeln!(log, "{line}");
}

#[cfg(test)]
mod tests;
