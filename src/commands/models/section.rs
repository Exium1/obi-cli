use clap::{ArgAction, Parser, Subcommand, ValueEnum};

use crate::commands::models::args::{
  HeadingMatchingArgs, InputValue, NoteArgs, WriteOutputArgs, WriteSafetyArgs,
};

#[derive(ValueEnum, Clone, Debug)]
enum Mode {
  Append,
  Replace,
  Prepend,
}

#[derive(Parser, Debug)]
#[command(
  about = "Update a section in a note by heading",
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
  /// New content to add. ('-' to use stdin)
  #[arg(long, value_name = "TEXT|-")]
  pub content: InputValue,

  /// Section's heading ('# ' prefix required)  
  #[arg(short = 'H', long, value_name = "H", help_heading = "Heading Matching")]
  pub heading: String,

  #[command(flatten)]
  pub matching: HeadingMatchingArgs,

  /// Don't add a newline between old and new section
  #[arg(long, help_heading = "Heading Matching")]
  pub inline: bool,

  #[command(flatten)]
  pub safety: WriteSafetyArgs,

  #[command(flatten)]
  pub output: WriteOutputArgs,

  #[command(flatten)]
  pub note: NoteArgs,

  #[arg(
    short,
    long,
    action = ArgAction::Help,
    help = "Print help",
    help_heading = "Other",
  )]
  help: Option<bool>,
}
