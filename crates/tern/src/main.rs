use clap::{Parser, Subcommand};
use std::{fs, process::ExitCode};

#[derive(Parser)]
#[command(
    name = "tern",
    version,
    about = "Diff two SQL schema files and print what changed"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Compare two schema files. Exits 1 when they differ.
    Diff { old: String, new: String },
}

fn main() -> ExitCode {
    let Command::Diff { old, new } = Cli::parse().command;
    let read = |p: &str| fs::read_to_string(p).map_err(|e| format!("tern: cannot read {p}: {e}"));
    let (old, new) = match (read(&old), read(&new)) {
        (Ok(o), Ok(n)) => (tern::parse(&o), tern::parse(&n)),
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let changes = tern::diff(&old, &new);
    for line in &changes {
        println!("{line}");
    }
    if changes.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
