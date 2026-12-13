use clap::{ArgAction, ArgGroup, Args, Parser};
use serde::Deserialize;

use crate::{commands::models::args::{InputValue, NoteArgs, WriteOutputArgs, WriteSafetyArgs}, core::errors::ObiError, utils::file::read_stdin_content};

#[derive(Parser, Debug)]
#[command(
  about = "Replace matched text in a note",
  disable_help_flag = true,
  disable_version_flag = true,
  override_usage = "obi replace (--old <OLD|-> --new <NEW|-> | --json-input) [OPTIONS]"
)]
pub struct ReplaceCommand {
  #[command(flatten)]
  pub text: OldNewTextArgs,

  #[command(flatten)]
  pub matching: MatchingArgs,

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

#[derive(Args, Debug)]
#[command(next_help_heading = "Text Selections")]
pub struct OldNewTextArgs {
  /// Old text to be replaced. ('-' to use stdin; ignore with --json_input)
  #[arg(long, value_name = "OLD|-", required_unless_present = "json_input")]
  pub old: Option<InputValue>,

  /// New text to replace. ('-' to use stdin; ignore with --json_input)
  #[arg(long, value_name = "NEW|-", required_unless_present = "json_input")]
  pub new: Option<InputValue>,

  /// Read {"old": "...", "new": "..."} from stdin.
  #[arg(long = "json-input", conflicts_with_all = ["old", "new"])]
  pub json_input: bool,
}

impl OldNewTextArgs {
  pub fn resolve_input(self, allow_empty: bool) -> Result<(String, String), ObiError> {
    let old: String;
    let new: String;

    if self.json_input {
      let stdin = read_stdin_content()?;
      let json_input: JSONInput = match serde_json::from_str(stdin.as_str()) {
        Ok(json) => json,
        Err(_) => return Err(ObiError::JSONInputInvalid()),
      };

      old = json_input.old;
      new = json_input.new;
    } else {
      (old, new) = match (self.old, self.new) {
        (Some(InputValue::Dash), Some(InputValue::Text(new_s))) => (read_stdin_content()?, new_s),
        (Some(InputValue::Text(old_s)), Some(InputValue::Dash)) => (old_s, read_stdin_content()?),
        (Some(InputValue::Text(old_s)), Some(InputValue::Text(new_s))) => (old_s, new_s),
        _ => return Err(ObiError::JSONInputInvalid()),
      };
    }

    // Check if old is empty
    if old.is_empty() {
      return Err(ObiError::ContentIsEmpty());
    }

    // Check if new is empty and allowed
    if new.is_empty() && !allow_empty {
      return Err(ObiError::ContentIsEmpty());
    }

    Ok((old, new))
  }
}

#[derive(Args, Debug)]
#[group(multiple = false)]
#[command(next_help_heading = "Text Matching")]
pub struct MatchingArgs {
  /// Select which occurrence of old string to replace
  #[arg(long, value_name = "N", value_parser = clap::value_parser!(u16).range(1..))]
  pub occurrence: Option<u16>,

  /// Select all occurrences of the old string to replace
  #[arg(long)]
  pub all: bool,
}

#[derive(Debug, Deserialize)]
pub struct JSONInput {
  pub old: String,
  pub new: String,
}
