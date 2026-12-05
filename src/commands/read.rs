use std::{
  io::{self, IsTerminal},
  ops::RangeInclusive,
};

use clap::{ArgAction, Args, Parser};

use crate::{
  cli::Runnable,
  commands::models::args::NoteArgs,
  core::{
    file_path::FilePath,
    formatting::{Format, FormatType, SuccessReadOutput},
  },
  errors::ObiError,
  util::{add_line_numbers, new_line_type, parse_line_range},
  utils::file::{hash_content, read},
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
    // Get file paths
    let FilePath {
      relative: path_relative,
      absolute: path_absolute,
    } = FilePath::new(self.note.path.as_ref(), self.note.name.as_ref())?;

    // Fetch content
    let file_content = read(&path_absolute)?;
    let owned_section: String; // Holds ownership in the outer scope
    let parsed_content: &String; // Your existing default
    let line_range: RangeInclusive<usize>;

    // part args
    let new_line = new_line_type(&file_content);

    if let Some(heading) = self.part.heading {
      // Verify heading match count is valid
      let matches = heading_match_count(&file_content, &heading);

      if matches == 0 {
        return Err(ObiError::AnchorNotFound());
      } else if matches > 1 && self.matching.occurrence.is_none()
        || matches < self.matching.occurrence.unwrap_or(1)
      {
        return Err(ObiError::AnchorAmbiguous {
          anchor: heading,
          count: matches,
        });
      }

      // Convert 1 based index to 0 based
      let nth_occurrence = self.matching.occurrence.unwrap_or(1).saturating_sub(1);

      if let Some((section, lr)) = extract_section(&file_content, &heading, nth_occurrence, true) {
        owned_section = section;
        parsed_content = &owned_section;
        line_range = lr;
      } else {
        return Err(ObiError::HeadingNotFound(heading));
      }
    } else if let Some(line) = self.part.line {
      // Calculate line range for `line` arg
      if let Some(lr) = parse_line_range(&line) {
        let total_lines = file_content.split(&new_line).count();

        if lr.end() > &total_lines {
          return Err(ObiError::LineOutOfRange {
            start: *(lr.start()),
            end: *(lr.end()),
            total: total_lines,
          });
        }

        owned_section = get_line_slice(&file_content, &lr);
        parsed_content = &owned_section;
        line_range = lr;
      } else {
        return Err(ObiError::InvalidLine {
          input: line,
          reason: "line or line range could not be parsed".into(),
        });
      }
    } else {
      parsed_content = &file_content;
      line_range = 1..=parsed_content.split(&new_line).count();
    }

    // Format or number output
    if let Some(f) = self.output.format {
      // Get some additional info for formatting
      let hash = hash_content(&file_content);
      let read_output = SuccessReadOutput::new(
        "ok".to_string(),
        path_relative,
        hash,
        parsed_content,
        &line_range,
        line_range.end() - line_range.start() + 1,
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
      print!("{:}", add_line_numbers(&parsed_content, line_range.start()))
    } else {
      print!("{:}", &parsed_content);
    }

    if io::stdout().is_terminal() {
      println!(); // Adds a newline only in an interactive terminal
    }

    Ok(())
  }
}

/// Given [`content`], see how many [`heading`] occurrences there are. (accounts for code fencing)
pub fn heading_match_count(content: &String, heading: &String) -> usize {
  let mut heading_occurrences = 0;
  let mut fenced = false;
  let new_line = new_line_type(content);

  for line in content.split(&new_line) {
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

/// Returns content and line off set of content
/// Requires content, heading, and nth (0-indexed)
pub fn extract_section(
  content: &String,
  heading: &String,
  nth: usize,
  mut include_heading: bool,
) -> Option<(String, RangeInclusive<usize>)> {
  let mut capturing = false;
  let mut result = Vec::new();
  let mut target_level = 0;
  let mut matches_seen = 0;
  let mut line_start = 0;
  let mut fenced = false;
  let new_line = new_line_type(content);

  for (i, line) in content.split(&new_line).enumerate() {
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

            if !include_heading {
              line_start = line_start + 1;
            }
          }
          matches_seen += 1;
        }
      }
    }

    if capturing {
      if !include_heading {
        include_heading = true;
        continue;
      }
      result.push(line);
    }
  }

  if result.is_empty() {
    None
  } else {
    Some((
      result.join(&new_line),
      line_start..=(line_start.saturating_add(result.len()).saturating_sub(1)),
    ))
  }
}

// 1 indexed
fn get_line_slice(text: &str, range: &RangeInclusive<usize>) -> String {
  let start = range.start() - 1;
  let end = range.end() - 1;
  let count = end.saturating_sub(start) + 1;
  let new_line = new_line_type(text);

  text
    .split(&new_line)
    .skip(start)
    .take(count)
    .collect::<Vec<_>>()
    .join(&new_line)
}
