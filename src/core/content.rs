use std::{ops::RangeInclusive, path::Path};

use log::debug;

use crate::{
  core::errors::ObiError,
  utils::{
    file::fs_read,
    formatting::{hash_content, new_line_type},
  },
};

#[derive(Debug)]
pub struct Content {
  /// Raw text of section, including heading and newlines
  text: String,
  /// Hash of text
  hash: String,
  /// Line range of text (note relative; 1-based)
  line_range: RangeInclusive<usize>,
}

impl Content {
  pub fn new(text: String) -> Self {
    let hash = hash_content(&text);
    let new_line = new_line_type(&text);
    let lines = text.split(&new_line).count();

    Self {
      text: text,
      hash: hash,
      line_range: 1..=lines,
    }
  }

  pub fn read(path: &Path) -> Result<Self, ObiError> {
    let file_text = fs_read(path)?;
    let content = Content::new(file_text);

    Ok(content)
  }

  // GETTERS
  pub fn text(&self) -> &String {
    &self.text
  }

  pub fn hash(&self) -> &String {
    &self.hash
  }

  pub fn line_range(&self) -> &RangeInclusive<usize> {
    &self.line_range
  }
}

/// Content builder to prevent hash calc every string update
#[derive(Default, Debug)]
pub struct ContentBuilder {
  /// Raw text of section, including heading and newlines
  text: Option<String>,
  /// Hash of text
  hash: Option<String>,
  /// Line range of text (note relative; 1-based)
  line_range: Option<RangeInclusive<usize>>,
}

impl ContentBuilder {
  pub fn new() -> Self {
    Self::default()
  }

  pub fn with_text(&mut self, text: String) {
    self.text = Some(text);
  }

  pub fn with_hash(&mut self, hash: String) {
    self.hash = Some(hash);
  }

  pub fn with_line_range(&mut self, lr: RangeInclusive<usize>) {
    self.line_range = Some(lr);
  }

  pub fn text(&mut self) -> Option<&mut String> {
    self.text.as_mut()
  }

  pub fn line_range(&mut self) -> Option<&mut RangeInclusive<usize>> {
    self.line_range.as_mut()
  }

  pub fn build(self) -> Content {
    let text = self.text.unwrap();
    let hash = self.hash.unwrap_or(hash_content(&text));
    let new_line = new_line_type(&text);
    let lines = text.split(&new_line).count();
    let line_range = self.line_range.unwrap_or(1..=lines);

    Content {
      text,
      hash,
      line_range,
    }
  }
}
