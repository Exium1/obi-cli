use std::ops::RangeInclusive;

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
  input
    .split(&new_line)
    .enumerate()
    .map(|(i, line)| format!("{:>2}: {}", i + offset, line))
    .collect::<Vec<_>>()
    .join(&new_line)
}

/// 1 indexed
pub fn parse_line_range(l: &String) -> Option<RangeInclusive<usize>> {
  // Split on '-' (or ',' if you want standard sed syntax)
  if let Some((start_str, end_str)) = l.split_once('-') {
    let start = start_str.trim().parse::<usize>().ok()?;
    let end = end_str.trim().parse::<usize>().ok()?;
    Some(start..=end)
  } else {
    let single = l.trim().parse::<usize>().ok()?;
    Some(single..=single) // A single line is just a range from N to N
  }
}
