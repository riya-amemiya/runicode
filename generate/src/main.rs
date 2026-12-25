mod source;
mod tables;
#[cfg(test)]
mod tests;
mod write;

use source::Source;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

type Result<T> = std::result::Result<T, String>;

const VERSION: &str = "17.0.0";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("generate: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let source = Source::new(VERSION, root.join("target/ucd").join(VERSION));
    let text = tables::generate(&source)?;
    let output = root.join("src/tables.rs");
    fs::write(&output, text).map_err(|e| format!("{}: {e}", output.display()))?;
    let status = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .arg(&output)
        .status()
        .map_err(|e| format!("rustfmt: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("rustfmt: {status}"))
    }
}
