mod tracker;

pub use tracker::{parse_json_line, GapReport, ParseError, Tracker, TxRecord};

use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum CliError {
    Usage(String),
    Io(String),
    Parse { line: usize, message: String },
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(f, "{message}"),
            Self::Io(message) => write!(f, "io error: {message}"),
            Self::Parse { line, message } => write!(f, "line {line}: {message}"),
        }
    }
}

impl std::error::Error for CliError {}

pub struct Cli {
    pub path: PathBuf,
    pub address: String,
    pub start: u64,
}

pub fn parse_cli<I, S>(args: I) -> Result<Cli, CliError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut path = None;
    let mut address = None;
    let mut start = 0u64;
    let mut args = args.into_iter();

    while let Some(raw) = args.next() {
        let arg = raw.as_ref();
        match arg {
            "--address" => {
                let value = args
                    .next()
                    .ok_or_else(|| CliError::Usage("missing value for --address".to_string()))?;
                address = Some(value.as_ref().to_string());
            }
            "--start" => {
                let value = args
                    .next()
                    .ok_or_else(|| CliError::Usage("missing value for --start".to_string()))?;
                start = value
                    .as_ref()
                    .parse::<u64>()
                    .map_err(|_| CliError::Usage("--start must be a non-negative integer".to_string()))?;
            }
            "-h" | "--help" => return Err(CliError::Usage(usage())),
            _ if arg.starts_with('-') => {
                return Err(CliError::Usage(format!("unknown option: {arg}")));
            }
            _ => {
                if path.is_some() {
                    return Err(CliError::Usage("expected one JSONL path".to_string()));
                }
                path = Some(PathBuf::from(arg));
            }
        }
    }

    let path = path.ok_or_else(|| CliError::Usage("missing JSONL path".to_string()))?;
    let address = address.ok_or_else(|| CliError::Usage("missing --address".to_string()))?;
    Ok(Cli {
        path,
        address,
        start,
    })
}

pub fn usage() -> String {
    "usage: nonces <txs.jsonl> --address <address> [--start <nonce>]".to_string()
}

pub fn scan<R: BufRead>(reader: R) -> Result<Tracker, CliError> {
    let mut tracker = Tracker::new();
    for (index, line) in reader.lines().enumerate() {
        let line = line.map_err(|error| CliError::Io(error.to_string()))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let tx = parse_json_line(trimmed).map_err(|error| CliError::Parse {
            line: index + 1,
            message: error.to_string(),
        })?;
        tracker.record(tx);
    }
    Ok(tracker)
}

pub fn analyze_file(path: &Path, address: &str, start: u64) -> Result<GapReport, CliError> {
    let file = File::open(path)
        .map_err(|error| CliError::Io(format!("{}: {error}", path.display())))?;
    let tracker = scan(BufReader::new(file))?;
    Ok(tracker.report(address, start))
}

pub fn print_report(report: &GapReport) {
    println!("address {}", report.address);
    println!("start {}", report.start);
    println!("observed {}", report.observed);
    println!("unique {}", report.unique);
    println!("gaps {}", report.gaps_label());
    println!("duplicates {}", report.duplicates_label());
    println!("next_nonce {}", report.next_nonce);
}

pub fn run<I, S>(args: I) -> Result<bool, CliError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let cli = parse_cli(args)?;
    let report = analyze_file(&cli.path, &cli.address, cli.start)?;
    print_report(&report);
    Ok(report.is_clean())
}
