use std::{convert::Infallible, str::FromStr};

use clap::{ArgAction, Parser, Subcommand, ValueEnum};

use crate::commands::models::args::{NoteArgs, OutputArgs, WriteSafetyArgs};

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

#[derive(Debug, Clone, PartialEq)]
pub enum InputValue {
  Text(String),
  Dash,
}

impl FromStr for InputValue {
  type Err = Infallible;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    if s == "-" {
      Ok(InputValue::Dash)
    } else {
      Ok(InputValue::Text(s.to_string()))
    }
  }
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
  pub content: InputValue,

  /// Nth section when >1 headings (1-indexed)
  #[arg(long, value_name = "N", value_parser = clap::value_parser!(u16).range(1..))]
  pub occurrence: Option<u16>,

  /// Section's heading ('# ' prefix required)  
  #[arg(short = 'H', long, value_name = "H")]
  pub heading: String,

  /// Include subsections when matching
  #[arg(long = "subsections")]
  pub subsections: bool,

  #[command(flatten)]
  pub note: NoteArgs,

  #[command(flatten)]
  pub safety: WriteSafetyArgs,

  #[command(flatten)]
  pub output: OutputArgs,

  #[arg(
    short,
    long,
    action = ArgAction::Help,
    help = "Print help",
    help_heading = "Other",
  )]
  help: Option<bool>,
}
