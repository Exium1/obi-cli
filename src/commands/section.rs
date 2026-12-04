use clap::{ArgAction, Args, Parser, Subcommand, ValueEnum};

use crate::{cli::Runnable, errors::ObiError};

#[derive(ValueEnum, Clone, Debug)]
enum Mode {
  Append,
  Replace,
  Prepend,
}

#[derive(Parser, Debug)]
#[command(
  about = "Update a section in a note",
  disable_help_flag = true,
  disable_version_flag = true,
  disable_help_subcommand = true,
  override_usage = "obi section <append|prepend|replace> [OPTIONS]"
)]
pub struct SectionCommand {
  #[command(subcommand)]
  mode: SectionSubCommands,

  #[arg(
    short,
    long,
    action = ArgAction::Help,
    help = "Print help",
    help_heading = "Other",
  )]
  help: Option<bool>,
}

#[derive(Debug, Subcommand)]
enum SectionSubCommands {
  Append(SharedSectionCommand),
  Prepend(SharedSectionCommand),
  Replace(SharedSectionCommand),
}

// Internal enum representing just the mode, completely decoupled from clap
#[derive(Debug, Clone, Copy)]
enum SectionMode {
  Append,
  Prepend,
  Replace,
}

#[derive(Parser, Debug)]
#[command(
  about = "Update a section in a note",
  disable_help_flag = true,
  disable_version_flag = true
)]
pub struct SharedSectionCommand {
  #[arg(long)]
  path: Option<String>,

  #[arg(long)]
  name: Option<String>,

  /// New text to replace. ('-' to use stdin)
  #[arg(long, value_name = "TEXT|-")]
  content: String,

  /// Show diff without writing to note
  #[arg(long = "dry-run")]
  dry_run: bool,

  #[arg(
    short,
    long,
    action = ArgAction::Help,
    help = "Print help",
    help_heading = "Other",
  )]
  help: Option<bool>,
}

impl Runnable for SectionCommand {
  fn run(self) -> Result<(), ObiError> {
    let mode = match self.mode {
      SectionSubCommands::Append(_) => (SectionMode::Append),
      SectionSubCommands::Prepend(_) => (SectionMode::Prepend),
      SectionSubCommands::Replace(_) => (SectionMode::Replace),
    };

    println!("BELLO!");
    println!("{:?}", mode);
    Ok(())
  }
}
