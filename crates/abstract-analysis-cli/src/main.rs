mod config_file;
mod text;

use std::{error::Error, io, io::Write, path::PathBuf, process::ExitCode};

use abstract_analysis::measure;
use clap::{Parser, Subcommand, ValueEnum};

/// Measures a repo with metrics that are defined the same way in every language.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Prints the metrics of a directory.
    Measure {
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Read in place of `abstract-analysis.toml` in the directory.
        #[arg(long, value_name = "FILE")]
        config: Option<PathBuf>,
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    /// For reading, and can change at any time.
    Text,
    /// For storing.
    Json,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    let Command::Measure {
        path,
        config,
        format,
    } = cli.command;
    let config = config_file::read(&path, config.as_deref())?;
    let report = measure(&path, &config)?;
    let output = match format {
        Format::Text => text::render(&report),
        Format::Json => serde_json::to_string_pretty(&report)? + "\n",
    };
    io::stdout().write_all(output.as_bytes())?;
    Ok(())
}
