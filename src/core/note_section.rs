use std::{collections::HashMap, ops::RangeInclusive};

use log::debug;

use crate::utils::formatting::new_line_type;

#[derive(Debug)]
pub struct NoteSection {
  /// Trimmed heading
  heading: String,
  /// Raw text of section, including heading and newlines
  text: String,
  /// Level of heading (hash count)
  level: u8,
  /// Line range where start is line of heading
  line_range: RangeInclusive<usize>,
  /// Which occurrences of this heading name
  occurrence: u16,
}

impl NoteSection {
  pub fn from(text: &String) -> Vec<Self> {
    let mut sections: Vec<NoteSection> = Vec::new();
    let mut headings_count: HashMap<String, u16> = HashMap::new();
    let mut fenced = false;

    let new_line = new_line_type(text);
    let mut iter = text.split(&new_line).enumerate().peekable();

    loop {
      if let Some((idx, line)) = iter.next() {
        // Read line
        let i = idx + 1;
        let trimmed = line.trim_start();
        let hashes = trimmed.chars().take_while(|&c| c == '#').count();
        let is_heading = hashes > 0 && trimmed.chars().nth(hashes) == Some(' ');
        let cond_new_line = match iter.peek().is_none() {
          true => "",
          false => &new_line,
        };

        if trimmed.starts_with("```") {
          fenced = !fenced;
        } else if !fenced && !trimmed.starts_with('>') {
          if is_heading {
            *headings_count.entry(trimmed.to_string()).or_insert(0) += 1;

            sections.push(NoteSection {
              heading: trimmed.to_string(),
              text: trimmed.to_string() + cond_new_line,
              level: hashes as u8,
              line_range: i..=i,
              occurrence: *headings_count.get(trimmed).unwrap_or(&0),
            });

            continue;
          }
        }

        if let Some(prev) = sections.last_mut() {
          prev.text.push_str(line);
          prev.text.push_str(cond_new_line);
          prev.line_range = *prev.line_range.start()..=i;
        }
      } else {
        break;
      }
    }

    for section in &sections {
      debug!("{:?}", section);
    }

    sections
  }

  // GETTERS
  pub fn heading(&self) -> &String {
    &self.heading
  }

  pub fn text(&self) -> &String {
    &self.text
  }

  pub fn level(&self) -> &u8 {
    &self.level
  }

  pub fn line_range(&self) -> &RangeInclusive<usize> {
    &self.line_range
  }

  pub fn occurrence(&self) -> &u16 {
    &self.occurrence
  }
}
