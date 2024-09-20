mod config;
mod doctor;

use cipher_core::build_info;
use clap::{Parser, Subcommand, ValueEnum};
use doctor::{make_doctor_report, render_human};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "cipher",
    about = "Cipher Trader algorithmic trading and research platform",
    subcommand_required = true,
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(subcommand, about = "Inspect startup configuration")]
    Config(ConfigCommand),
    #[command(about = "Show product and build version")]
    Version,
    #[command(about = "Validate the Rust runtime")]
    Doctor {
        #[arg(long, value_enum, default_value_t = CliOutput::Human)]
        output: CliOutput,
    },
}

#[derive(Subcommand)]
enum ConfigCommand {
    Validate {
        #[arg(long)]
        file: std::path::PathBuf,
        #[arg(long, value_enum, default_value_t = CliOutput::Human)]
        output: CliOutput,
    },
}

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
enum CliOutput {
    #[default]
    Human,
    Json,
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Config(ConfigCommand::Validate { file, output }) => {
            match config::validate(&file) {
                Ok(digest) => {
                    match output {
                        CliOutput::Human => println!("valid configuration ({digest})"),
                        CliOutput::Json => println!(
                            "{}",
                            serde_json::json!({
                                "schema": "cipher-config-validation/1", "status": "ok", "digest": digest
                            })
                        ),
                    }
                    ExitCode::SUCCESS
                }
                Err(message) => {
                    eprintln!("{message}");
                    ExitCode::from(2)
                }
            }
        }
        Command::Version => {
            let build = build_info();
            println!("{} {}", build.product, build.version);
            ExitCode::SUCCESS
        }
        Command::Doctor { output } => {
            let report = make_doctor_report();
            match output {
                CliOutput::Human => print!("{}", render_human(&report)),
                CliOutput::Json => println!(
                    "{}",
                    serde_json::to_string(&report)
                        .expect("doctor report contains only serializable values")
                ),
            }
            if report.status == "ok" {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            }
        }
    }
}
