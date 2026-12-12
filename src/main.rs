mod cli;
mod commands;
mod core;
mod utils;

use clap::Parser;
use log::error;

use crate::{
  cli::{Cli, Commands, Runnable},
  core::obsidian,
};
use std::process::ExitCode;

fn main() -> ExitCode {
  let cli: Cli = Cli::parse();

  env_logger::Builder::new()
    .format_timestamp(None)
    .filter_level(cli.verbose.log_level_filter())
    .init();

  let result = match cli.command {
    Commands::Read(cmd) => cmd.run(),
    Commands::Replace(cmd) => cmd.run(),
    Commands::Section(cmd) => cmd.run(),
    Commands::Outline(cmd) => cmd.run(),
    Commands::Hash(cmd) => cmd.run(),
    Commands::External(args) => obsidian::run(args, true).map(|_| ()),
  };

  match result {
    Ok(_) => ExitCode::SUCCESS,
    Err(e) => {
      error!("Error: {e}");
      return ExitCode::from(e.exit_code());
    }
  }
}
