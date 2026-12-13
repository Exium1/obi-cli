use std::collections::HashMap;

use log::{debug, info};

use crate::{
  core::{
    content::{Content, ContentBuilder},
    note_section::{NoteSection, NoteSectionBuilder},
  },
  utils::formatting::new_line_type,
};

#[derive(Debug)]
pub struct NoteOutline {
  sections: Vec<NoteSection>,
}

impl From<&Content> for NoteOutline {
  fn from(content: &Content) -> Self {
    info!("Generating note outline from content..");

    let text = content.text();
    let mut sections: Vec<NoteSectionBuilder> = Vec::new();
    let mut headings_count: HashMap<String, u16> = HashMap::new();
    let mut fenced = false;

    let new_line = new_line_type(text);
    let mut iter = text.split(&new_line).enumerate().peekable();

    while let Some((idx, line)) = iter.next() {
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

          let mut content_builder = ContentBuilder::new();
          content_builder.with_text(trimmed.to_string() + cond_new_line);

          let mut section_builder = NoteSectionBuilder::new();
          section_builder.with_heading(trimmed.to_string());
          section_builder.with_level(hashes as u8);
          section_builder.with_content(content_builder);
          section_builder.with_occurrence(*headings_count.get(trimmed).unwrap_or(&0));

          sections.push(section_builder);

          continue;
        }
      }

      if let Some(prev) = sections.last_mut() {
        prev.content().map(|c| {
          c.text().map(|t| {
            t.push_str(line);
            t.push_str(cond_new_line)
          })
        });

        prev.content().map(|c| {
          c.line_range().map(|lr| {
            *lr = *lr.start()..=i;
          })
        });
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
    self
      .sections()
      .iter()
      .map(|s| s.heading().eq(heading))
      .count() as u16
  }

  pub fn get(&self, heading: &str, occurrence: u16) -> Option<&NoteSection> {
    self
      .sections()
      .iter()
      .find(|s| s.heading() == heading && *s.occurrence() == occurrence)
  }
}
