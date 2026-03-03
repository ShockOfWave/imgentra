mod cli;
mod config;
mod error;
mod generate;
mod optimize;
mod providers;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match (&cli.command, &cli.prompt) {
        (Some(Commands::Config(args)), _) => {
            println!("Config command: {:?}", args.action);
        }
        (Some(Commands::Optimize(args)), _) => {
            println!("Optimize: {}", args.prompt);
        }
        (None, Some(prompt)) => {
            if cli.globals.optimize {
                println!("Optimize + Generate: {}", prompt);
            } else {
                println!("Generate: {}", prompt);
            }
        }
        (None, None) => {
            Cli::parse_from(["imgentra", "--help"]);
        }
    }

    Ok(())
}
