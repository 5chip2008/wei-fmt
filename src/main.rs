use std::env;
use std::process::ExitCode;

use weifmt::{format_wei_str, WeiError};

const USAGE: &str = "usage: weifmt <wei>";

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let raw = match args.next() {
        Some(value) => value,
        None => {
            eprintln!("{USAGE}");
            eprintln!("formats an integer wei amount as an exact decimal ether string");
            return ExitCode::from(2);
        }
    };

    if args.next().is_some() {
        eprintln!("weifmt: expected exactly one argument");
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }

    match format_wei_str(&raw) {
        Ok(ether) => {
            println!("{ether}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            report_error(&err);
            ExitCode::from(2)
        }
    }
}

fn report_error(err: &WeiError) {
    match err {
        WeiError::Empty => eprintln!("weifmt: empty wei value"),
        WeiError::InvalidDigit(ch) => eprintln!("weifmt: invalid digit {ch:?}"),
        WeiError::Overflow => eprintln!("weifmt: value overflows u128"),
    }
}
