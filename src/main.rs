use crate::scanner::ScanError;
use std::io::{BufRead, Write};
use std::iter::Scan;

mod ast;
mod parser;
pub mod scanner;
pub mod token;

struct Lox {
    had_error: bool,
    had_runtime_error: bool,
}

impl Lox {
    pub fn new() -> Self {
        Self {
            had_error: false,
            had_runtime_error: false,
        }
    }

    pub fn run_file(&self, path: &std::path::Path) -> std::io::Result<()> {
        let source = std::fs::read_to_string(path)?;
        Self::run(source);
        Ok(())
    }

    pub fn run_prompt(&mut self) -> std::io::Result<()> {
        let stdin = std::io::stdin();
        let mut reader = std::io::BufReader::new(stdin.lock());

        loop {
            println!("> ");
            let mut line = String::new();
            reader.read_line(&mut line)?;

            if line.trim().is_empty() {
                break;
            }

            Self::run(line);
            self.had_runtime_error = false;
            println!();
        }

        Ok(())
    }

    fn run(source: String) {
        let mut scanner = scanner::Scanner::new(source);
        // TODO: Make the scanner return a struct rather than just a vector of tokens, faulting at a singular error
        let tokens: Result<Vec<token::Token>, scanner::ScanError> = scanner.scan_tokens();

        match tokens {
            Ok(tokens) => {
                for token in tokens {
                    println!("{:?}", token);
                }
            }
            Err(scan_error) => match (scan_error) {
                ScanError::UnknownCharacter(line, c) => {
                    error(line, format!("Unknown character found: {c}"))
                }
                ScanError::InvalidNumber(line) => error(line, "Invalid number found".into()),
            },
        }
    }
}

pub fn error(line: usize, message: String) {
    report(line, "".into(), message).expect("Writing an error failed!");
}

fn report(line: usize, at_where: String, message: String) -> Result<(), std::io::Error> {
    writeln!(
        std::io::stderr(),
        "[line {line}] Error {at_where}: {message}"
    )?;

    Ok(())
}

fn main() -> Result<(), std::io::Error> {
    let args: Vec<String> = std::env::args().collect();
    let mut lox = Lox::new();

    if args.len() > 2 {
        println!("Usage: rlox [script]");
        std::process::exit(64);
    } else if args.len() == 2 {
        lox.run_file(std::path::Path::new(&args[0]))?;
    } else {
        lox.run_prompt()?;
    }

    Ok(())
}
