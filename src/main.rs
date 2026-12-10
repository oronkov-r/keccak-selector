use std::env;
use std::process::ExitCode;

use selectors::selector_hex;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let mut signatures = Vec::new();

    for arg in env::args().skip(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("{} {}", env!("CARGO_PKG_NAME"), VERSION);
                return ExitCode::SUCCESS;
            }
            value if value.starts_with('-') => {
                eprintln!("unknown flag: {value}");
                return ExitCode::from(2);
            }
            value => signatures.push(value.to_string()),
        }
    }

    if signatures.is_empty() {
        eprintln!("usage: selector [OPTIONS] <SIGNATURE>...");
        return ExitCode::from(2);
    }

    for signature in signatures {
        println!("0x{}\t{}", selector_hex(&signature), signature);
    }

    ExitCode::SUCCESS
}

fn print_help() {
    println!("selector - compute 4-byte selectors with local Keccak-256");
    println!();
    println!("Usage: selector [OPTIONS] <SIGNATURE>...");
    println!();
    println!("Options:");
    println!("  -h, --help       show this help");
    println!("  -V, --version    show version");
    println!();
    println!("Example:");
    println!("  selector transfer(address,uint256)");
}
