use std::{ops::RangeInclusive, path::Path};

use log::debug;

use crate::{
  core::errors::ObiError,
  utils::{
    file::fs_read,
    formatting::{hash_content, new_line_type},
  },
};

#[derive(Debug, PartialEq)]
pub struct Content {
  /// Raw text of section, including heading and newlines
  text: String,
  /// Hash of text
  hash: String,
  /// Line range of text (note relative; 1-based)
  line_range: RangeInclusive<usize>,
  /// If last piece of content & text ends at the end of the file with no newline
  last: bool,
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
      last: true, // Content is full note, so it is also last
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

  pub fn text_trimmed(&self) -> String {
    let new_line = new_line_type(&self.text);

    if let Some(trimmed) = self.text.strip_suffix(&new_line) {
      trimmed.to_string()
    } else {
      self.text.clone()
    }
  }

  /// Trim newline at end of text if this content is NOT last
  pub fn text_auto(&self) -> String {
    if self.last {
      self.text.clone()
    } else {
      self.text_trimmed()
    }
  }

  pub fn hash(&self) -> &String {
    &self.hash
  }

  pub fn line_range(&self) -> &RangeInclusive<usize> {
    &self.line_range
  }

  pub fn get_lines(&self, lr: &RangeInclusive<usize>) -> Result<String, ObiError> {
    let line_range = self.line_range();
    let lr_start = lr.start();
    let lr_end = lr.end();

    if !line_range.contains(&lr_start) || !line_range.contains(&lr_end) {
      return Err(ObiError::LineOutOfRange {
        start: *(lr_start),
        end: *(lr_end),
        total: line_range.clone().count(),
      });
    }

    let new_line = new_line_type(self.text());

    Ok(
      self
        .text()
        .split(&new_line)
        .skip(lr_start.clone() - 1)
        .take(lr_end - lr_start + 1)
        .collect::<Vec<_>>()
        .join(&new_line),
    )
  }
}

/// Content builder to prevent hash calc every string update
#[derive(Default, Debug)]
pub struct ContentBuilder {
  /// Raw text of section, including heading and newlines
  text: Option<String>,
  /// Hash of text
  hash: Option<String>,
  /// Line range of text as tuple (note relative; 1-based)
  line_range: Option<(usize, usize)>,
  /// If last piece of content & text ends at the end of the file with no newline
  last: bool,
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

  pub fn with_line_range(&mut self, lr: (usize, usize)) {
    self.line_range = Some(lr);
  }

  pub fn with_last(&mut self, last: bool) {
    self.last = last;
  }

  pub fn text(&mut self) -> Option<&mut String> {
    self.text.as_mut()
  }

  pub fn line_range(&mut self) -> Option<&mut (usize, usize)> {
    self.line_range.as_mut()
  }

  pub fn last(&mut self) -> bool {
    self.last
  }

  pub fn build(self) -> Content {
    let text = self.text.unwrap();
    let hash = self.hash.unwrap_or(hash_content(&text));
    let last = self.last;
    let new_line = new_line_type(&text);
    let lines = text.split(&new_line).count();
    let lr = self.line_range.unwrap_or((1, lines));

    Content {
      text,
      hash,
      line_range: (lr.0)..=(lr.1),
      last,
    }
  }
}
