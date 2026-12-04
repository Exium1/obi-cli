use clap::{ArgAction, ArgGroup, Args, Parser, ValueEnum};
use serde::Deserialize;
use similar::TextDiff;
use std::{convert::Infallible, str::FromStr};

use crate::{
  cli::Runnable,
  core::obsidian::{obsidian_file, obsidian_open, obsidian_vault},
  errors::ObiError,
  util::{hash_content, read_stdin_content},
  utils::{
    file::{read, write},
    formatting::{Format, FormatType, SuccessWriteOutput},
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

#[derive(ValueEnum, Clone, Debug, PartialEq, Eq)]
enum OpenType {
  New,
  Current,
}

#[derive(Parser, Debug)]
#[command(
  about = "Replace text in a note",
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
  /// Open this note after replacing [default: current]
  #[arg(
    long,
    num_args = 0..=1,
    value_name = "T",
    default_missing_value = "current"
  )]
  open: Option<OpenType>,
}

#[derive(Debug, Deserialize)]
struct JSONInput {
  old: String,
  new: String,
}

impl Runnable for ReplaceCommand {
  fn run(self) -> Result<(), ObiError> {
    // Read stdin if required
    let stdin: String =
      if self.text.old.eq(&InputValue::Dash) || self.text.new.eq(&InputValue::Dash) {
        if self.text.old.eq(&InputValue::Dash)
          && self.text.new.eq(&InputValue::Dash)
          && !self.text.json_input
        {
          return Err(ObiError::JSONInputInvalid());
        }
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
      None => obsidian_file(None, self.note.name.as_ref())?.path, // Default to active file if needed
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
    let hash_new = hash_content(&updated_content);

    // If dry run, format output
    if !self.safety.dry_run {
      // Write
      write(&path_absolute, &updated_content)?;
      let verify_write = read(&path_absolute)?;
      if hash_new != hash_content(&verify_write) {
        return Err(ObiError::ContentHashUnexpected(hash_new));
      }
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
          path_relative.clone(),
          hash_new,
          "replace".to_string(),
          self.safety.dry_run,
          diff_output,
        );

        if let Some(output_formatted) = write_output.format_to(&f) {
          println!("{:}", output_formatted);
        } else {
          return Err(ObiError::OutputFormatFailure(
            format!("{:?}", f),
            format!("{:?}", write_output),
          ));
        }
      } else if self.safety.dry_run {
        println!("{}", diff_output);
      }
    }

    // Open in tab or newtab if applicable
    if let Some(open_type) = self.output.open {
      obsidian_open(open_type.eq(&OpenType::New), &path_relative)?;
    }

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
  let count = result.matches(old).count();
  let anchor_ambiguous_error = ObiError::AnchorAmbiguous {
    anchor: old.into(),
    count: count,
  };
  let anchor_missing_error = ObiError::AnchorNotFound();

  if let Some(n) = occurrence {
    if let Some(nth) = n.checked_sub(1) {
      if let Some((idx, matched)) = result.match_indices(old).nth(nth) {
        result.replace_range(idx..idx + matched.len(), new);
      } else {
        return Err(anchor_missing_error);
      }
    } else {
      return Err(anchor_ambiguous_error);
    }
  } else if all {
    result = result.replace(old, new);
  } else {
    let count = result.matches(old).count();

    if count > 1 {
      return Err(anchor_ambiguous_error);
    } else if count == 0 {
      return Err(anchor_missing_error);
    }

    result = result.replacen(old, new, 1);
  }

  Ok(result)
}
