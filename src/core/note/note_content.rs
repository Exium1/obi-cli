use std::cell::OnceCell;

use log::debug;

use crate::{
  core::{
    errors::ObiError,
    note::{
      note::{NEWLINE, Note},
      note_outline::NoteOutline,
      note_section::NoteSection,
    },
  },
  utils::{formatting::hash_content, line_range::LineRange},
};

#[derive(Debug, PartialEq)]
pub struct NoteContent {
  /// Raw text of
  text: String,
  /// Hash of text
  hash: String,
  /// Lazy loaded since it is some more compute
  outline: OnceCell<NoteOutline>,
}

impl NoteContent {
  pub fn new(text: String) -> Self {
    let hash = hash_content(&text);

    Self {
      text: text,
      hash: hash,
      outline: OnceCell::new(),
    }
  }

  // GETTERS
  pub fn text(&self) -> &String {
    &self.text
  }

  pub fn text_of(&self, section: &NoteSection) -> String {
    self.get_lines(section.line_range()).unwrap()
  }

  // pub fn text_trimmed(&self) -> String {
  //   if let Some(trimmed) = self.text.strip_suffix(NEWLINE) {
  //     trimmed.to_string()
  //   } else {
  //     self.text.clone()
  //   }
  // }

  // /// Trim newline at end of text if this content is NOT last
  // pub fn text_auto(&self) -> String {
  //   if self.last {
  //     self.text.clone()
  //   } else {
  //     self.text_trimmed()
  //   }
  // }

  pub fn hash(&self) -> &String {
    &self.hash
  }

  pub fn line_range(&self) -> LineRange {
    (1, self.text().split(NEWLINE).count()).into()
  }

  pub fn get_lines(&self, lr: &LineRange) -> Result<String, ObiError> {
    let line_range = self.line_range();
    let lr_start = lr.start;
    let lr_end = lr.end;

    if !line_range.contains(lr_start) || !line_range.contains(lr_end) {
      return Err(ObiError::LineOutOfRange {
        start: lr_start,
        end: lr_end,
        total: line_range.clone().count(),
      });
    }

    Ok(
      self
        .text()
        .split(NEWLINE)
        .skip(lr_start.clone() - 1)
        .take(lr_end - lr_start + 1)
        .collect::<Vec<_>>()
        .join(NEWLINE),
    )
  }

  pub fn outline(&self) -> &NoteOutline {
    let out = self.outline.get_or_init(|| self.text().into());

    // for sec in out.sections() {
    //   debug!("{:?}", sec);
    // }

    out
  }

  pub fn matches_hash(&self, expected: &str) -> bool {
    self.hash == expected
  }

  pub fn write(&mut self, text: String) {
    self.text = text;
  }

  pub fn byte_offset(&self, line: usize) -> usize {
    self
      .text
      .split_inclusive(NEWLINE)
      .take(line)
      .map(str::len)
      .sum()
  }
}

pub struct NoteContentEditor<'a> {
  pub note: &'a mut Note,
}

impl NoteContentEditor<'_> {
  pub fn write(self, text: String) -> Result<(), ObiError> {
    self.note.content_mut().text = text;
    let _ = self.note.write()?;

    Ok(())
  }

  pub fn content(&self) -> &NoteContent {
    self.note.content()
  }

  pub fn section(&self, index: usize) -> Option<&NoteSection> {
    self.note.content().outline().sections().get(index)
  }

  pub fn replace_lines(self, line_range: LineRange, text: &String) -> Result<(), ObiError> {
    let lines_new: Vec<&str> = text.split(NEWLINE).collect();
    let mut lines: Vec<&str> = self.content().text().split(NEWLINE).collect();
    let len = lines.len();

    let LineRange { start, end } = line_range;

    if start == 0 || end + 1 < start || start > len + 1 || end > len {
      return Err(ObiError::JSONInputInvalid()); // TODO: update to invalid line
    }

    lines.splice((start - 1)..end, lines_new);

    self.note.content_mut().text = lines.join(NEWLINE);

    Ok(())
  }

  pub fn insert_at(self, at: usize, text: &str) {
    let content = self.note.content_mut();
    content.text.insert_str(at, text);
    content.hash = hash_content(content.text());
    content.outline.take();
  }
}
