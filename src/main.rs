use std::fs;
use std::process::{Command, ExitCode};
use std::thread;
use std::time::Duration;

use chrono::Utc;
use clap::{Parser, Subcommand};
use cli_crontab::parse_cron;

#[derive(Parser, Debug)]
#[command(
    name = "cli-crontab",
    version,
    about = "Cron expression parser, inspector, and scheduler"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Validate a cron expression and print the next N scheduled UTC run times
    Next {
        /// Cron expression (e.g. "*/15 9-17 * * 1-5" or "@daily")
        expr: String,
        /// Number of upcoming timestamps to display
        #[arg(short = 'n', long = "count", default_value_t = 5)]
        count: usize,
    },
    /// Parse a crontab file and preview upcoming runs for each entry
    Inspect {
        /// Path to crontab file
        file: String,
    },
    /// Run a crontab file in the foreground, firing matching commands every minute
    Run {
        /// Path to crontab file
        file: String,
    },
}

fn parse_crontab_file(
    path: &str,
) -> Result<Vec<(String, cli_crontab::CronSchedule, String)>, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let mut jobs = Vec::new();
    for (idx, raw) in content.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (expr, cmd) = if line.starts_with('@') {
            let mut parts = line.splitn(2, char::is_whitespace);
            let e = parts.next().unwrap_or("");
            let c = parts.next().unwrap_or("").trim();
            (e.to_string(), c.to_string())
        } else {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 6 {
                return Err(format!(
                    "line {}: expected 5 cron fields + command",
                    idx + 1
                ));
            }
            (parts[..5].join(" "), parts[5..].join(" "))
        };
        let sched = parse_cron(&expr).map_err(|e| format!("line {}: {e}", idx + 1))?;
        jobs.push((expr, sched, cmd));
    }
    Ok(jobs)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Commands::Next { expr, count } => match parse_cron(&expr) {
            Ok(sched) => {
                let runs = sched.next_runs(Utc::now(), count);
                for dt in runs {
                    println!("{}", dt.format("%Y-%m-%d %H:%M UTC"));
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("cli-crontab: {err}");
                ExitCode::FAILURE
            }
        },
        Commands::Inspect { file } => match parse_crontab_file(&file) {
            Ok(jobs) => {
                let now = Utc::now();
                for (expr, sched, cmd) in jobs {
                    let next = sched
                        .next_runs(now, 1)
                        .first()
                        .map(|d| d.format("%Y-%m-%d %H:%M UTC").to_string())
                        .unwrap_or_else(|| "never".to_string());
                    println!("{expr:<18} | next: {next} | cmd: {cmd}");
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("cli-crontab: {err}");
                ExitCode::FAILURE
            }
        },
        Commands::Run { file } => match parse_crontab_file(&file) {
            Ok(jobs) => {
                eprintln!("cli-crontab: watching {} job(s)...", jobs.len());
                loop {
                    let now = Utc::now();
                    for (_, sched, cmd) in &jobs {
                        if sched.matches(now) {
                            eprintln!("[{}] firing: {cmd}", now.format("%H:%M UTC"));
                            let _ = Command::new("sh").args(["-c", cmd]).spawn();
                        }
                    }
                    let sleep_secs = 60 - now.timestamp().rem_euclid(60);
                    thread::sleep(Duration::from_secs(sleep_secs as u64));
                }
            }
            Err(err) => {
                eprintln!("cli-crontab: {err}");
                ExitCode::FAILURE
            }
        },
    }
}
