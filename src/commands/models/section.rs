use clap::{ArgAction, Parser, Subcommand, ValueEnum};

use crate::commands::models::args::{NoteArgs, WriteSafetyArgs};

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
  pub mode: SectionSubCommands,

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
pub enum SectionSubCommands {
  /// Add content to the end of the section
  Append(SharedSectionCommand),
  /// Add content to the beginning of the section
  Prepend(SharedSectionCommand),
  /// Overwrite the existing section content
  Replace(SharedSectionCommand),
}

// Internal enum representing just the mode, completely decoupled from clap
#[derive(Debug, Clone, Copy)]
pub enum SectionMode {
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
  /// New text to replace. ('-' to use stdin)
  #[arg(long, value_name = "TEXT|-")]
  content: String,

  /// Section's heading ('# ' prefix required)  
  #[arg(long, value_name = "H")]
  heading: String,

  #[command(flatten)]
  note: NoteArgs,

  #[command(flatten)]
  safety: WriteSafetyArgs,

  #[arg(
    short,
    long,
    action = ArgAction::Help,
    help = "Print help",
    help_heading = "Other",
  )]
  help: Option<bool>,
}
