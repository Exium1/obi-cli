use log::debug;

use crate::{
  core::{
    errors::ObiError,
    note::note::{NEWLINE, Note},
  },
  utils::line_range::LineRange,
};

#[derive(Debug, PartialEq)]
pub struct NoteSection {
  /// Trimmed heading
  heading: String,
  /// Level of heading (hash count)
  level: u8,
  /// Which occurrences of this heading name
  occurrence: u16,
  /// note-relative, 1-based
  line_range: LineRange,
}

impl NoteSection {
  // GETTERS
  pub fn heading(&self) -> &String {
    &self.heading
  }

  pub fn level(&self) -> &u8 {
    &self.level
  }

  pub fn occurrence(&self) -> &u16 {
    &self.occurrence
  }

  pub fn line_range(&self) -> &LineRange {
    &self.line_range
  }

  pub fn builder() -> NoteSectionBuilder {
    NoteSectionBuilder::default()
  }
}

pub struct NoteSectionEditor<'a> {
  pub note: &'a mut Note,
  pub lines: LineRange,
  pub index: usize,
}

impl NoteSectionEditor<'_> {
  pub fn write(&mut self) -> Result<(), ObiError> {
    self.note.write()
  }

  pub fn replace(&mut self, text: &String) -> Result<(), ObiError> {
    let content_editor = self.note.content_editor();
    let after_heading_text = (self.lines.start + 1, self.lines.end);
    content_editor.replace_lines(after_heading_text.into(), text)?;

    Ok(())
  }

  pub fn append(&mut self, text: &String, inline: bool) -> Result<(), ObiError> {
    let content_editor = self.note.content_editor();
    let end_index = content_editor.content().byte_offset(self.lines.end);
    let before_insert = &content_editor.content().text()[..end_index];
    let shifted_index = before_insert.trim_end_matches(['\n', '\r']).len();

    if inline && self.lines.count() > 1 {
      content_editor.insert_at(shifted_index, text);
    } else {
      content_editor.insert_at(shifted_index, &format!("{}{}", NEWLINE, text));
    }

    Ok(())
  }

  pub fn prepend(&mut self, text: &String, inline: bool) -> Result<(), ObiError> {
    let content_editor = self.note.content_editor();
    let start_index = content_editor.content().byte_offset(self.lines.start);
    let before_insert = &content_editor.content().text()[..start_index];

    if !before_insert.ends_with(NEWLINE) {
      content_editor.insert_at(start_index, &format!("{}{}", NEWLINE, text));
    } else if inline {
      content_editor.insert_at(start_index, text);
    } else {
      content_editor.insert_at(start_index, &format!("{}{}", text, NEWLINE));
    }

    Ok(())
  }
}

#[derive(Default, Debug)]
pub struct NoteSectionBuilder {
  heading: Option<String>,
  level: Option<u8>,
  occurrence: Option<u16>,
  line_range: Option<(usize, usize)>,
}

impl NoteSectionBuilder {
  pub fn with_heading(&mut self, text: String) {
    self.heading = Some(text);
  }

  pub fn with_level(&mut self, level: u8) {
    self.level = Some(level);
  }

  pub fn with_occurrence(&mut self, occurrence: u16) {
    self.occurrence = Some(occurrence);
  }

  pub fn with_line_range(&mut self, line_range: (usize, usize)) {
    self.line_range = Some(line_range);
  }

  pub fn line_range(&mut self) -> Option<&mut (usize, usize)> {
    self.line_range.as_mut()
  }

  pub fn build(self) -> NoteSection {
    NoteSection {
      heading: self.heading.unwrap(),
      level: self.level.unwrap(),
      occurrence: self.occurrence.unwrap(),
      line_range: self.line_range.unwrap().into(),
    }
  }
}
