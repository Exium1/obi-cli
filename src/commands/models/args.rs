use clap::{Args, ValueEnum};
use similar::{ChangeTag, TextDiff};
use std::{fmt::Write, path::PathBuf};

use crate::core::output::FormatType;

#[derive(Args, Debug)]
#[command(next_help_heading = "Note")]
pub struct NoteArgs {
  /// Name of note [default: active file]
  #[arg(short, long)]
  pub name: Option<String>,

  /// Path of note [default: active file]
  #[arg(short, long)]
  pub path: Option<String>,

  /// Path of vault
  #[arg(long)]
  pub vault: Option<PathBuf>,
}

#[derive(Args, Debug)]
#[command(next_help_heading = "Safety")]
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

  /// Context lines in diff
  #[arg(long, default_value_t = 3, value_name = "N")]
  pub context: usize,
}

impl WriteSafetyArgs {
  pub fn diff_string(&self, old: &String, new: &String) -> String {
    let diff = TextDiff::from_lines(old, new);
    let mut results: Vec<String> = Vec::new();

    for (idx, group) in diff.grouped_ops(self.context).iter().enumerate() {
      if idx > 0 {
        results.push(format!("--- | --- | ...")); // Separator between hunks
      }

      for op in group {
        for change in diff.iter_changes(op) {
          let sign = match change.tag() {
            ChangeTag::Delete => "-",
            ChangeTag::Insert => "+",
            ChangeTag::Equal => " ",
          };

          let old_line = change
            .old_index()
            .map(|i| format!("{:>3}", i + 1))
            .unwrap_or_else(|| "   ".to_string());
          let new_line = change
            .new_index()
            .map(|i| format!("{:>3}", i + 1))
            .unwrap_or_else(|| "   ".to_string());

          results.push(format!("{} | {} | {}{}", old_line, new_line, sign, change));
        }
      }
    }

    results.join("")
  }
}

#[derive(ValueEnum, Clone, Debug, PartialEq, Eq)]
pub enum OpenType {
  New,
  Current,
}

#[derive(Args, Debug)]
#[command(next_help_heading = "Output")]
pub struct OutputArgs {
  /// Open this note after replacing [default: current]
  #[arg(
    long,
    num_args = 0..=1,
    value_name = "T",
    default_missing_value = "current"
  )]
  pub open: Option<OpenType>,

  /// Print hash, lines, range, content as format
  #[arg(short, long, value_enum, value_name = "F", help_heading = "Output")]
  pub format: Option<FormatType>,
}
