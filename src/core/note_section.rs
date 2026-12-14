use crate::core::content::{Content, ContentBuilder};

#[derive(Debug, PartialEq)]
pub struct NoteSection {
  /// Trimmed heading
  heading: String,
  /// Content (including heading)
  content: Content,
  /// Level of heading (hash count)
  level: u8,
  /// Which occurrences of this heading name
  occurrence: u16,
}

impl NoteSection {
  // GETTERS
  pub fn heading(&self) -> &String {
    &self.heading
  }

  pub fn content(&self) -> &Content {
    &self.content
  }

  pub fn level(&self) -> &u8 {
    &self.level
  }

  pub fn occurrence(&self) -> &u16 {
    &self.occurrence
  }
}

#[derive(Default, Debug)]
pub struct NoteSectionBuilder {
  heading: Option<String>,
  content: Option<ContentBuilder>,
  level: Option<u8>,
  occurrence: Option<u16>,
}

impl NoteSectionBuilder {
  pub fn new() -> Self {
    Self::default()
  }

  pub fn with_heading(&mut self, text: String) {
    self.heading = Some(text);
  }

  pub fn with_content(&mut self, content: ContentBuilder) {
    self.content = Some(content);
  }

  pub fn with_level(&mut self, level: u8) {
    self.level = Some(level);
  }

  pub fn with_occurrence(&mut self, occurrence: u16) {
    self.occurrence = Some(occurrence);
  }

  pub fn content(&mut self) -> Option<&mut ContentBuilder> {
    self.content.as_mut()
  }

  pub fn build(self) -> NoteSection {
    NoteSection {
      heading: self.heading.unwrap(),
      content: self.content.unwrap().build(),
      level: self.level.unwrap(),
      occurrence: self.occurrence.unwrap(),
    }
  }
}
