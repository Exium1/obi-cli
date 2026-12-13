use clap::{Args, ValueEnum};
use std::{convert::Infallible, path::PathBuf, str::FromStr};

use crate::{
  core::{errors::ObiError, output::FormatType},
  utils::file::read_stdin_content,
};

#[derive(Args, Debug)]
#[command(next_help_heading = "Note Selection")]
pub struct NoteArgs {
  /// Name of note [default: active file]
  #[arg(short, long)]
  pub name: Option<String>,

  /// Path of note [default: active file]
  #[arg(short, long)]
  pub path: Option<String>,

  /// Path of vault (if Obsidian is closed) [default: active vault]
  #[arg(long)]
  pub vault: Option<PathBuf>,
}

#[derive(Args, Debug)]
#[command(next_help_heading = "Write Safety")]
pub struct WriteSafetyArgs {
  /// Abort unless the note's current hash is H
  #[arg(long = "expected-hash", value_name = "H")]
  pub expected_hash: Option<String>,

  /// Allow new content to be empty (deleting)
  #[arg(long = "allow-empty")]
  pub allow_empty: bool,

  /// Show diff without writing to note
  #[arg(long = "dry-run")]
  pub dry_run: bool,
}

#[derive(ValueEnum, Clone, Debug, PartialEq, Eq)]
pub enum OpenType {
  New,
  Current,
}

#[derive(Args, Debug)]
#[command(next_help_heading = "Output")]
pub struct WriteOutputArgs {
  /// Open this note after replacing [default: current]
  #[arg(
    long,
    num_args = 0..=1,
    value_name = "T",
    default_missing_value = "current"
  )]
  pub open: Option<OpenType>,

  /// Print hash, lines, range, content as format
  #[arg(short, long, value_enum, value_name = "F")]
  pub format: Option<FormatType>,
}

#[derive(Args, Debug)]
#[group(multiple = false)]
#[command(next_help_heading = "Output")]
pub struct ReadOutputArgs {
  /// Prefix each line with its line number
  #[arg(long)]
  pub numbered: bool,

  /// Print hash, lines, range, content as format
  #[arg(short, long, value_enum, value_name = "F")]
  pub format: Option<FormatType>,
}

#[derive(Args, Debug)]
#[command(next_help_heading = "Heading Matching")]
pub struct HeadingMatchingArgs {
  /// Nth section when >1 headings (1-indexed)
  #[arg(short = 'N', long, value_name = "N", value_parser = clap::value_parser!(u16).range(1..))]
  pub occurrence: Option<u16>,

  /// Include subsections when matching a heading
  #[arg(long = "subsections")]
  pub subsections: bool,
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

impl InputValue {
  pub fn parse(self, allow_empty: bool) -> Result<String, ObiError> {
    let content = match self {
      InputValue::Dash => read_stdin_content()?,
      InputValue::Text(txt) => txt,
    };

    if content.is_empty() && !allow_empty {
      return Err(ObiError::ContentIsEmpty());
    }

    Ok(content)
  }
}
