use clap::{ArgAction, ArgGroup, Args, Parser};
use serde::Deserialize;

use crate::commands::models::{
  args::{NoteArgs, OutputArgs, WriteSafetyArgs},
  section::InputValue,
};

#[derive(Parser, Debug)]
#[command(
  about = "Replace matched text in a note",
  group(
    ArgGroup::new("matching")
      .required(false)
      .args(["occurrence", "all"]),
  ),
  disable_help_flag = true,
  disable_version_flag = true,
  override_usage = "obi replace (--old <OLD|-> --new <NEW|-> | --json-input) [OPTIONS]"
)]
pub struct ReplaceCommand {
  #[command(flatten)]
  pub text: TextArgs,

  #[command(flatten)]
  pub note: NoteArgs,

  #[command(flatten)]
  pub matching: MatchingArgs,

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

#[derive(Args, Debug)]
#[command(next_help_heading = "Text")]
pub struct TextArgs {
  /// Old text to be replaced. ('-' to use stdin)
  #[arg(long, value_name = "OLD|-", required_unless_present = "json_input")]
  pub old: Option<InputValue>,

  /// New text to replace. ('-' to use stdin)
  #[arg(long, value_name = "NEW|-", required_unless_present = "json_input")]
  pub new: Option<InputValue>,

  /// Read {"old": "...", "new": "..."} from stdin.
  #[arg(long = "json-input", conflicts_with_all = ["old", "new"])]
  pub json_input: bool,
}

#[derive(Args, Debug)]
#[group(multiple = false)]
#[command(next_help_heading = "Matching")]
pub struct MatchingArgs {
  /// Select which occurrence of old string to replace
  #[arg(long, value_name = "N")]
  pub occurrence: Option<usize>,

  /// Select all occurrences of the old string to replace
  #[arg(long)]
  pub all: bool,
}

#[derive(Debug, Deserialize)]
pub struct JSONInput {
  pub old: String,
  pub new: String,
}
