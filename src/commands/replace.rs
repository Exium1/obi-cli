use clap::{ArgAction, ArgGroup, Args, Parser};
use serde::{Deserialize, Serialize};
use similar::TextDiff;
use std::{convert::Infallible, str::FromStr};

use crate::{
  cli::Runnable,
  core::obsidian::{obsidian_create, obsidian_file, obsidian_open, obsidian_read, obsidian_vault},
  errors::ObiError,
  util::{hash_content, read_stdin_content},
  utils::{
    file::{read, write},
    formatting::{Format, FormatType, LinesOutput, SuccessWriteOutput},
  },
};

#[derive(Debug, Clone, PartialEq)]
enum InputValue {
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
  about = "Replace text in a note",
  group(
    ArgGroup::new("open_location")
      .required(false)
      .args(["open", "new_tab"]),
  ),
  group(
    ArgGroup::new("matching")
      .required(false)
      .args(["occurrence", "all"]),
  ),
  disable_help_flag = true,
  disable_version_flag = true,
)]
pub struct ReplaceCommand {
  #[command(flatten)]
  note: NoteArgs,

  #[command(flatten)]
  text: TextArgs,

  #[command(flatten)]
  matching: MatchingArgs,

  #[command(flatten)]
  safety: SafetyArgs,

  #[command(flatten)]
  output: OutputArgs,

  /// Print hash, lines, range, content as format
  #[arg(short, long, value_enum, value_name = "F", help_heading = "Output")]
  format: Option<FormatType>,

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
#[command(next_help_heading = "Note")]
pub struct NoteArgs {
  /// Name of note [default: active file]
  #[arg(short, long)]
  pub name: Option<String>,

  /// Path of note [default: active file]
  #[arg(short, long)]
  pub path: Option<String>,
}

#[derive(Args, Debug)]
#[command(next_help_heading = "Text")]
struct TextArgs {
  /// Old text to be replace. ('-' to use stdin)
  #[arg(long, value_name = "OLD|-")]
  old: InputValue,

  /// New text to replace. ('-' to use stdin)
  #[arg(long, value_name = "NEW|-")]
  new: InputValue,

  /// Read {"old": "...", "new": "..."} from stdin.
  #[arg(long = "json-input")]
  json_input: bool,
}

#[derive(Args, Debug)]
#[group(multiple = false)]
#[command(next_help_heading = "Matching")]
struct MatchingArgs {
  /// Select which occurrence of old string to replace
  #[arg(long, value_name = "N")]
  occurrence: Option<usize>,

  /// Select all occurrences of the old string to replace
  #[arg(long)]
  all: bool,
}

#[derive(Args, Debug)]
#[command(next_help_heading = "Safety")]
struct SafetyArgs {
  /// Abort unless the note's current hash is H
  #[arg(long = "expected-hash", value_name = "H")]
  expected_hash: Option<String>,

  /// Allow an empty 'new' string (deleting)
  #[arg(long = "allow-empty")]
  allow_empty: bool,

  /// Show diff without writing to note
  #[arg(long = "dry-run")]
  dry_run: bool,

  /// Context lines in diff
  #[arg(long, default_value_t = 3, value_name = "N")]
  context: usize,
}

#[derive(Args, Debug)]
#[command(next_help_heading = "Output")]
struct OutputArgs {
  /// Open this note after replacing
  #[arg(long)]
  open: bool,

  /// Open this note in a new tab after replacing
  #[arg(long = "newtab")]
  new_tab: bool,
}

#[derive(Debug, Deserialize)]
struct JSONInput {
  old: String,
  new: String,
}

#[derive(Debug, Serialize)]
struct JSONOutputLines {
  before: usize,
  after: usize,
}

#[derive(Debug, Serialize)]
struct JSONOutput {
  path: String,
  hash: String,
  lines: JSONOutputLines,
}

impl Runnable for ReplaceCommand {
  fn run(self) -> Result<(), ObiError> {
    // Read stdin if required
    let stdin: String =
      if self.text.old.eq(&InputValue::Dash) || self.text.new.eq(&InputValue::Dash) {
        read_stdin_content()?
      } else {
        "".to_string()
      };

    // Convert from json input if required
    let json_input: Option<JSONInput> = if self.text.json_input {
      match serde_json::from_str(stdin.as_str()) {
        Ok(json) => Some(json),
        Err(_) => return Err(ObiError::JSONInputInvalid()),
      }
    } else {
      None
    };

    // Form `old` and `new`
    let old: &String = match &self.text.old {
      InputValue::Dash => match &json_input {
        Some(i) => &i.old,
        None => &stdin,
      },
      InputValue::Text(s) => &s,
    };

    let new: &String = match &self.text.new {
      InputValue::Dash => match &json_input {
        Some(i) => &i.new,
        None => &stdin,
      },
      InputValue::Text(s) => &s,
    };

    // Check if old is empty
    if old.is_empty() {
      return Err(ObiError::ContentIsEmpty());
    }

    // Check if new is empty and allowed
    if new.is_empty() && !self.safety.allow_empty {
      return Err(ObiError::ContentIsEmpty());
    }

    // Get vault path and target file path (defaults to active)
    let vault_meta = obsidian_vault()?;
    let path_relative = match self.note.path {
      Some(path) => path,
      None => obsidian_file()?.path, // Default to active file
    };
    let path_absolute = vault_meta.path.join(&path_relative);

    // Get note contents using absolute path
    let read_output = read(&path_absolute)?;

    // If provided hash, check if matching
    if let Some(expected_hash) = self.safety.expected_hash {
      let actual_hash = hash_content(&read_output);
      if expected_hash != actual_hash {
        return Err(ObiError::ContentHashUnexpected(actual_hash));
      }
    }

    // Get new string with replaced content
    let updated_content = replace_content(
      &read_output,
      &old,
      &new,
      self.matching.occurrence,
      self.matching.all,
    )?;

    // If dry run, format output
    if !self.safety.dry_run {
      // Write
      write(&path_absolute, &updated_content)?;
    }

    // Create diff only if it will be displayed.
    if self.format.is_some() || self.safety.dry_run {
      // Generate diff
      let diff = TextDiff::from_lines(&read_output, &updated_content);
      let diff_output = diff
        .unified_diff()
        .context_radius(self.safety.context) // Hides all unchanged lines
        .to_string();

      if let Some(f) = self.format {
        let write_output = SuccessWriteOutput::new(
          "ok".to_string(),
          path_relative,
          hash_content(&updated_content),
          "replace".to_string(),
          None,
          self.safety.dry_run,
          diff_output,
        );

        if let Some(output_formatted) = write_output.format_to(f) {
          println!("{:}", output_formatted);
        } else {
          println!("Unable to format the output.")
        }
      } else if self.safety.dry_run {
        println!("{}", diff_output);
      }
    }

    // Open in tab or newtab if applicable
    obsidian_open(self.output.new_tab)?;

    Ok(())
  }
}

fn replace_content(
  original: &String,
  old: &String,
  new: &String,
  occurrence: Option<usize>,
  all: bool,
) -> Result<String, ObiError> {
  let mut result = original.to_string();

  if let Some(n) = occurrence {
    if let Some(nth) = n.checked_sub(1) {
      if let Some((idx, matched)) = result.match_indices(old).nth(nth) {
        result.replace_range(idx..idx + matched.len(), new);
      }
    }
  } else if all {
    result = result.replace(old, new);
  } else {
    let count = result.matches(old).count();

    if count > 1 {
      return Err(ObiError::AnchorAmbiguous {
        anchor: old.into(),
        count,
      });
    }

    result = result.replacen(old, new, 1);
  }

  Ok(result)
}
