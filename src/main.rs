#![forbid(unsafe_code)]

use anyhow::Result;
use clap::Parser;
use prefixln::{format_line, PrefixOpts};
use std::io::{self, BufRead, Write};

#[derive(Parser)]
#[command(
    name = "prefixln",
    about = "Prefix each stdin line with a timestamp and optional tag"
)]
struct Cli {
    #[arg(long, help = "Bracketed tag inserted after the timestamp")]
    tag: Option<String>,
    #[arg(long, help = "Omit the timestamp prefix")]
    no_time: bool,
    #[arg(long, help = "Use ISO-8601 UTC timestamps")]
    utc: bool,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let opts = PrefixOpts {
        tag: cli.tag,
        no_time: cli.no_time,
        utc: cli.utc,
    };

    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        writeln!(stdout, "{}", format_line(&line, &opts))?;
    }
    stdout.flush()?;
    Ok(())
}
