use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::str::FromStr;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use serde_json::json;

use caiz::{Zone, ZoneDecl, load_zones, validate_zones, zone_of_ckg, zone_of_cot};

/// Read-only zone declaration checks: never matches orders, reserves slots,
/// observes quotas, or writes state.
#[derive(Parser)]
#[command(name = "caiz", version)]
struct Cli {
    /// Directory of zone declarations (`zones/`).
    #[arg(long, global = true, default_value = "zones")]
    zones: PathBuf,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Validate every zone declaration.
    Check {
        /// Print `{"zones": <count>, "errors": [...]}` as JSON.
        #[arg(long)]
        json: bool,
    },
    /// List the declared zones in zone order.
    List {
        /// Print a JSON array of `{id, label, why}` objects.
        #[arg(long)]
        json: bool,
    },
    /// Print the zone for a zone word of `ckg` or `cot`; exit 1 where no job may start.
    Map {
        /// Whose word it is.
        #[arg(long, value_enum)]
        from: Source,
        word: String,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Source {
    Ckg,
    Cot,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    match cli.command {
        Cmd::Check { json } => check(&cli.zones, json),
        Cmd::Map { from, word } => {
            let zone = match from {
                Source::Ckg => zone_of_ckg(&word)?,
                Source::Cot => zone_of_cot(&word)?,
            };
            println!("{zone}");
            Ok(ExitCode::SUCCESS)
        }
        Cmd::List { json } => {
            let zones = load_zones(&cli.zones)?;
            let ordered = sorted(&zones);
            if json {
                let rows: Vec<_> = ordered
                    .iter()
                    .map(|z| json!({"id": z.id, "label": z.label, "why": z.why}))
                    .collect();
                println!("{}", serde_json::to_string(&rows)?);
            } else {
                println!("id label why");
                for z in &ordered {
                    println!("{} {} {}", z.id, z.label, z.why);
                }
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn check(dir: &Path, json: bool) -> Result<ExitCode> {
    let zones = match load_zones(dir) {
        Ok(zones) => zones,
        Err(e) => {
            let message = format!("{e:#}");
            if json {
                println!(
                    "{}",
                    serde_json::to_string(&json!({"zones": 0, "errors": [message]}))?
                );
            } else {
                eprintln!("{message}");
            }
            return Ok(ExitCode::FAILURE);
        }
    };
    let result = validate_zones(&zones);
    let errors: Vec<String> = match &result {
        Ok(()) => Vec::new(),
        Err(e) => e.to_string().lines().map(str::to_owned).collect(),
    };
    if json {
        println!(
            "{}",
            serde_json::to_string(&json!({"zones": zones.len(), "errors": errors}))?
        );
    } else {
        for error in &errors {
            eprintln!("{error}");
        }
    }
    Ok(if result.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Declarations in `Zone` order (`public`, `private`, `confidential`); a
/// declaration whose id is not a zone sorts after them, by id.
fn sorted(zones: &BTreeMap<String, ZoneDecl>) -> Vec<ZoneDecl> {
    let mut out: Vec<ZoneDecl> = zones.values().cloned().collect();
    out.sort_by_key(|z| {
        let rank = match Zone::from_str(&z.id) {
            Ok(zone) => (0, zone),
            Err(_) => (1, Zone::Confidential),
        };
        (rank, z.id.clone())
    });
    out
}
