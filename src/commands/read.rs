use std::{
  io::{self, IsTerminal},
  ops::RangeInclusive,
};

use clap::{ArgAction, Args, Parser};

use crate::{
  cli::Runnable,
  commands::replace::NoteArgs,
  core::obsidian::{obsidian_file, obsidian_vault},
  errors::ObiError,
  util::{add_line_numbers, hash_content, new_line_type, parse_line_range},
  utils::{
    file::read,
    formatting::{Format, FormatType, SuccessReadOutput},
  },
};

#[derive(Parser, Debug)]
#[command(
  about = "Print a note, or part of one",
  disable_help_flag = true,
  disable_version_flag = true
)]
pub struct ReadCommand {
  #[command(flatten)]
  note: NoteArgs,

  #[command(flatten)]
  part: PartArgs,

  #[command(flatten)]
  matching: MatchingArgs,

  #[command(flatten)]
  output: OutputArgs,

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
#[group(multiple = false)]
#[command(next_help_heading = "Section (only one)")]
struct PartArgs {
  /// Only this section, heading included ('# ' prefix required)
  #[arg(short = 'H', long, value_name = "H")]
  heading: Option<String>,

  /// Only this line or inclusive range (1-based) (Ex: "14" or "2-7")
  #[arg(short, long, value_name = "N|N-M")]
  line: Option<String>,
}

#[derive(Args, Debug)]
#[command(next_help_heading = "Matching")]
struct MatchingArgs {
  /// Nth section when >1 headings
  #[arg(long, value_name = "N")]
  occurrence: Option<usize>,
}

#[derive(Args, Debug)]
#[group(multiple = false)]
#[command(next_help_heading = "Output")]
struct OutputArgs {
  /// Print hash, lines, range, content as format
  #[arg(short, long, value_enum, value_name = "F")]
  format: Option<FormatType>,

  /// Prefix each line with its line number
  #[arg(long)]
  numbered: bool,
}

impl Runnable for ReadCommand {
  fn run(self) -> Result<(), ObiError> {
    // Calculate absolute file path
    let vault_meta = obsidian_vault()?;
    let path_relative = match self.note.path {
      Some(path) => path,
      None => obsidian_file(None, self.note.name.as_ref())?.path, // Default to active file if needed
    };
    let path_absolute = vault_meta.path.join(&path_relative);

    // Fetch content
    let read_output = read(&path_absolute)?;
    let content: String;
    let mut line_start = 1;

    // part args
    let new_line = new_line_type(&read_output);
    if let Some(heading) = self.part.heading {
      // See if heading is sufficient
      let matches = heading_matches(&read_output, &heading);

      if matches == 0 {
        return Err(ObiError::AnchorNotFound());
      } else if matches > 1 && self.matching.occurrence.is_none() {
        return Err(ObiError::AnchorAmbiguous {
          anchor: heading,
          count: matches,
        });
      } else if matches < self.matching.occurrence.unwrap_or(1) {
        return Err(ObiError::AnchorAmbiguous {
          anchor: heading,
          count: matches,
        });
      }

      let nth_occurrence = self.matching.occurrence.unwrap_or(1).saturating_sub(1);

      if let Some((section, ls)) = extract_section(&read_output, &heading, nth_occurrence) {
        content = section;
        line_start = ls;
      } else {
        return Err(ObiError::AnchorNotFound()); // TODO: new error for this
      }
    } else if let Some(line) = self.part.line {
      // Calculate line range for `line` arg
      if let Some(lr) = parse_line_range(&line) {
        let total_lines = read_output.split(new_line).count();

        if lr.end() > &total_lines {
          return Err(ObiError::LineOutOfRange {
            start: *(lr.start()),
            end: *(lr.end()),
            total: total_lines,
          });
        }

        content = get_line_slice(&read_output, &lr);
        line_start = lr.start().clone();
      } else {
        return Err(ObiError::InvalidLine {
          input: line,
          reason: "line or line range could not be parsed".into(),
        });
      }
    } else {
      content = read_output.clone();
    }

    // Format or number output
    if let Some(f) = self.output.format {
      // Get some additional info for formatting
      let hash = hash_content(&read_output);
      let read_output = SuccessReadOutput::new(
        "ok".to_string(),
        path_relative,
        hash,
        content.clone(),
        line_start..=(line_start + content.split(new_line).count() - 1),
        Some(read_output.split(new_line).count()),
        None,
      );

      if let Some(output_formatted) = read_output.format_to(&f) {
        print!("{:}", output_formatted);
      } else {
        return Err(ObiError::OutputFormatFailure(
          format!("{:?}", f),
          format!("{:?}", read_output),
        ));
      }
    } else if self.output.numbered {
      print!("{:}", add_line_numbers(&content, line_start))
    } else {
      print!("{:}", &content);
    }

    if io::stdout().is_terminal() {
      println!(); // Adds a newline only in an interactive terminal
    }

    Ok(())
  }
}

pub fn heading_matches(content: &String, heading: &String) -> usize {
  let mut heading_occurrences = 0;
  let mut fenced = false;
  let new_line = new_line_type(content);

  for line in content.split(new_line) {
    let trimmed = line.trim_start();

    if trimmed.starts_with("```") {
      fenced = !fenced;
    } else if !fenced {
      if trimmed.starts_with(heading) {
        heading_occurrences += 1;
      }
    }
  }

  return heading_occurrences;
}

// Returns content and line off set of content
pub fn extract_section(content: &String, heading: &String, nth: usize) -> Option<(String, usize)> {
  let mut capturing = false;
  let mut fenced = false;
  let mut result = Vec::new();
  let mut target_level = 0;
  let mut matches_seen = 0;
  let mut fenced = false;
  let mut line_start = 0;
  let new_line = new_line_type(content);

  for (i, line) in content.split(new_line).enumerate() {
    let trimmed = line.trim_start();
    let hashes = trimmed.chars().take_while(|&c| c == '#').count();
    let is_heading = hashes > 0 && trimmed.chars().nth(hashes) == Some(' ');

    if trimmed.starts_with("```") {
      fenced = !fenced;
    } else if !fenced {
      if is_heading {
        if capturing {
          if hashes <= target_level {
            break;
          }
        } else if trimmed == heading {
          if matches_seen == nth {
            capturing = true;
            target_level = hashes;
            line_start = i + 1;
          }
          matches_seen += 1;
        }
      }
    }

    if capturing {
      result.push(line);
    }
  }

  if result.is_empty() {
    None
  } else {
    Some((result.join(new_line_type(content)), line_start))
  }
}

// 1 indexed
fn get_line_slice(text: &str, range: &RangeInclusive<usize>) -> String {
  let start = range.start() - 1;
  let end = range.end() - 1;
  let count = end.saturating_sub(start) + 1;
  let new_line = new_line_type(text);

  text
    .split(new_line)
    .skip(start)
    .take(count)
    .collect::<Vec<_>>()
    .join(new_line_type(text))
}
