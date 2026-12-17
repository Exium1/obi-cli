use similar::TextDiff;
use xxhash_rust::xxh3::xxh3_128;

use crate::{core::note::note::NEWLINE, utils::line_range::LineRange};

pub fn hash_content(text: &String) -> String {
  let hash = xxh3_128(text.as_bytes());
  format!("{:032x}", hash)
}

pub fn add_line_numbers(input: &str, offset: &usize) -> String {
  let new_line = NEWLINE;
  let width = input.lines().count().to_string().chars().count(); // Rough count

  input
    .split(&new_line)
    .enumerate()
    .map(|(i, line)| format!("{:>width$}: {}", i + offset, line))
    .collect::<Vec<_>>()
    .join(&new_line)
}

/// Parse a string into a line range (Ex: 3-5 or 6)
pub fn parse_line_range(l: &String) -> Option<LineRange> {
  if let Some((start_str, end_str)) = l.split_once('-') {
    let start = start_str.trim().parse::<usize>().ok()?;
    let end = end_str.trim().parse::<usize>().ok()?;

    if end < start {
      return None;
    };

    Some((start, end).into())
  } else {
    Some((1, 1).into()) // A single line is just a range from N to N
  }
}

pub fn diff_string(old: &String, new: &String) -> String {
  TextDiff::from_lines(old, new)
    .unified_diff()
    .context_radius(2) // Hides all unchanged lines
    .to_string()
}
