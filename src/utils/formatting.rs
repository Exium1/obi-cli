use std::ops::RangeInclusive;

use similar::TextDiff;
use xxhash_rust::xxh3::xxh3_128;

pub fn hash_content(text: &String) -> String {
  let hash = xxh3_128(text.as_bytes());
  format!("{:032x}", hash)
}

pub fn new_line_type(text: &str) -> String {
  return if text.contains("\r\n") {
    "\r\n".into()
  } else {
    "\n".into()
  };
}

pub fn add_line_numbers(input: &str, offset: &usize) -> String {
  let new_line = new_line_type(input);
  let width = input.lines().count().to_string().chars().count(); // Rough count

  input
    .split(&new_line)
    .enumerate()
    .map(|(i, line)| format!("{:>width$}: {}", i + offset, line))
    .collect::<Vec<_>>()
    .join(&new_line)
}

/// Parse a string into a line range (Ex: 3-5 or 6)
pub fn parse_line_range(l: &String) -> Option<RangeInclusive<usize>> {
  if let Some((start_str, end_str)) = l.split_once('-') {
    let start = start_str.trim().parse::<usize>().ok()?;
    let end = end_str.trim().parse::<usize>().ok()?;

    if end < start {
      return None;
    };

    Some(start..=end)
  } else {
    let single = l.trim().parse::<usize>().ok()?;
    Some(single..=single) // A single line is just a range from N to N
  }
}

/// Given [`content`], see how many [`heading`] occurrences there are. (accounts for code fencing)
pub fn heading_match_count(content: &String, heading: &String) -> usize {
  let mut heading_occurrences = 0;
  let mut fenced = false;
  let new_line = new_line_type(content);

  for line in content.split(&new_line) {
    let trimmed = line.trim();

    if trimmed.starts_with("```") {
      fenced = !fenced;
    } else if !fenced {
      if trimmed.eq(heading) {
        heading_occurrences += 1;
      }
    }
  }

  return heading_occurrences;
}

/// Returns content and line of set of content
/// Requires content, heading, and nth (0-indexed)
pub fn extract_section(
  content: &String,
  heading: &String,
  nth: usize,
  mut include_heading: bool,
  include_subsections: bool,
) -> Option<(String, RangeInclusive<usize>)> {
  let mut capturing = false;
  let mut result = Vec::new();
  let mut target_level = 0;
  let mut matches_seen = 0;
  let mut line_start = 0;
  let mut fenced = false;
  let mut quoted = false;
  let new_line = new_line_type(content);

  for (i, line) in content.split(&new_line).enumerate() {
    let trimmed = line.trim_start();
    let hashes = trimmed.chars().take_while(|&c| c == '#').count();
    let is_heading = hashes > 0 && trimmed.chars().nth(hashes) == Some(' ');

    if trimmed.starts_with("```") {
      fenced = !fenced;
    } else if !fenced {
      if trimmed.starts_with('>') {
        quoted = !quoted;
      } else if is_heading {
        if capturing {
          if hashes <= target_level || !include_subsections {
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

// Get context from a string given a 1-based inclusive line range
pub fn get_line_slice(text: &str, range: &RangeInclusive<usize>) -> String {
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

// Overwrite [`original`] with [`content`] given a specific line range, [`lines`]
pub fn update_by_range(
  original: &String,
  content: &String,
  lines: &RangeInclusive<usize>,
) -> String {
  let new_line = new_line_type(original);
  let mut line_iter = original.split(&new_line);

  let first = line_iter
    .by_ref()
    .take(lines.start().clone() - 1)
    .collect::<Vec<_>>()
    .join(&new_line);

  let skip_count = lines.clone().count();
  if skip_count > 0 {
    line_iter.by_ref().take(skip_count).for_each(drop);
  }

  let last = line_iter.collect::<Vec<_>>().join(&new_line);

  first + "\n" + content + "\n" + &last
}

pub fn diff_string(old: &String, new: &String) -> String {
  TextDiff::from_lines(old, new)
    .unified_diff()
    .context_radius(2) // Hides all unchanged lines
    .to_string()
}
