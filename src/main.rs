use std::env;
use std::process::ExitCode;

use sizeparse::{parse_size, Unit};

const USAGE: &str = "Usage: sizeparse <size> [--to <unit>] | Targets: bytes, bits, KB, MB, GB, TB, KiB, MiB, GiB, TiB";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    match run(&arguments) {
        Ok(output) => {
            println!("{}", output);
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{}", message);
            ExitCode::from(2)
        }
    }
}

fn run(arguments: &[String]) -> Result<String, String> {
    if arguments.is_empty() {
        return Err(USAGE.to_string());
    }
    if arguments.iter().any(|argument| argument == "-h" || argument == "--help") {
        return Ok(USAGE.to_string());
    }

    let input = &arguments[0];
    let mut target = Unit::Bytes;
    let mut index = 1;
    while index < arguments.len() {
        match arguments[index].as_str() {
            "--to" => {
                index += 1;
                if index >= arguments.len() {
                    return Err("--to requires a unit".to_string());
                }
                target = Unit::from_cli(&arguments[index])
                    .ok_or_else(|| format!("unknown target unit: {}", arguments[index]))?;
            }
            other => {
                return Err(format!("unexpected argument: {}", other));
            }
        }
        index += 1;
    }

    let bytes = parse_size(input).map_err(|error| error.to_string())?;
    Ok(format!("{} {}", target.from_bytes(bytes), target.suffix()))
}
