use std::collections::HashMap;

use log::{debug, info};

use crate::core::note::{
  note::NEWLINE,
  note_section::{NoteSection, NoteSectionBuilder},
};

#[derive(Debug, PartialEq)]
pub struct NoteOutline {
  sections: Vec<NoteSection>,
}

impl From<&String> for NoteOutline {
  fn from(text: &String) -> Self {
    info!("Generating note outline from text");

    let mut sections: Vec<NoteSectionBuilder> = Vec::new();
    let mut headings_count: HashMap<String, u16> = HashMap::new();
    let mut fenced = false;

    let mut iter = text.split(NEWLINE).enumerate().peekable();

    while let Some((idx, line)) = iter.next() {
      let i = idx + 1;
      let trimmed = line.trim_start();
      let hashes = trimmed.chars().take_while(|&c| c == '#').count();
      let is_heading = hashes > 0 && trimmed.chars().nth(hashes) == Some(' ');

      if trimmed.starts_with("```") {
        fenced = !fenced;
      } else if !fenced && !trimmed.starts_with('>') {
        if is_heading {
          *headings_count.entry(trimmed.to_string()).or_insert(0) += 1;

          let mut section_builder = NoteSection::builder();
          section_builder.with_line_range((i, i));
          section_builder.with_heading(trimmed.to_string());
          section_builder.with_level(hashes as u8);
          section_builder.with_occurrence(*headings_count.get(trimmed).unwrap_or(&0));

          sections.push(section_builder);

          continue;
        }
      }

      if let Some(prev) = sections.last_mut() {
        prev.line_range().map(|lr| *lr = (lr.0, i));
      }
    }

    NoteOutline {
      sections: sections.into_iter().map(|s| s.build()).collect(),
    }
  }
}

impl NoteOutline {
  pub fn sections(&self) -> &Vec<NoteSection> {
    &self.sections
  }

  // How many times a heading match is found
  pub fn matches(&self, heading: &String) -> u16 {
    let matches = self
      .sections()
      .iter()
      .filter(|s| s.heading() == heading)
      .count() as u16;

    info!("Heading \"{:}\" has {:} matches", heading, matches);

    matches
  }

  pub fn get(&self, heading: &str, occurrence: u16) -> Option<&NoteSection> {
    let section = self
      .sections()
      .iter()
      .find(|s| s.heading() == heading && *s.occurrence() == occurrence);

    info!("Found section: {:?}", section);

    section
  }

  pub fn index(&self, section: &NoteSection) -> Option<u16> {
    self
      .sections()
      .iter()
      .position(|s| s.eq(section))
      .and_then(|i| Some(i as u16))
  }

  /// get the requested note section and it's subsections
  pub fn get_full(&self, heading: &str, occurrence: u16) -> Option<Vec<&NoteSection>> {
    let top = self.get(heading, occurrence)?;
    let index = self.index(top)?;

    debug!("top: {:?}", top);
    debug!("index: {}", index);

    Some(
      self
        .sections()
        .iter()
        .skip(index as usize)
        .filter(|s| s.level() > top.level() || s.heading() == heading)
        .collect::<Vec<_>>(),
    )
  }
}
