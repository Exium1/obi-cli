use std::{
  cmp,
  io::{self, IsTerminal},
};

use log::debug;
use serde::Serialize;

use crate::{
  cli::Runnable,
  commands::models::outline::OutlineCommand,
  core::{
    errors::ObiError,
    note::{
      note::{Access, NEWLINE, Note},
      note_section::NoteSection,
    },
    output::{Format, SuccessOutlineOutput},
  },
  utils::line_range::LineRange,
};

impl Runnable for OutlineCommand {
  fn run(self) -> Result<(), ObiError> {
    let note = Note::new(self.note, Access::Read)?;
    let sections: Vec<OutlineSection> = note
      .content()
      .outline()
      .sections()
      .into_iter()
      .map(|s| OutlineSection::from(&note, s, self.peek))
      .collect();

    if let Some(f) = self.format {
      let output =
        SuccessOutlineOutput::new(note.path().relative(), note.content().hash(), sections);

      if let Some(output_formatted) = output.format_to(&f) {
        print!("{:}", output_formatted);
      } else {
        return Err(ObiError::OutputFormatFailure(
          format!("{:?}", f),
          format!("{:?}", output),
        ));
      }
    } else {
      let mut width = sections
        .iter()
        .max_by(|x, y| x.heading.chars().count().cmp(&y.heading.chars().count()))
        .map_or(20, |s| s.heading.chars().count());

      width = cmp::min(width, 100);

      for (i, section) in sections.iter().enumerate() {
        print!(
          "{0:<width$}\t({3}) [L{1}-{2}]",
          section.heading, section.line_range.start, section.line_range.end, section.occurrence
        );

        if let Some(peeked) = &section.peeked {
          println!();
          print!("{0}", peeked);
        }

        if !i.eq(&(sections.len() - 1)) {
          println!();
        }
      }
    }

    if io::stdout().is_terminal() {
      println!(); // Adds a newline only in an interactive terminal
    }

    Ok(())
  }
}

#[derive(Debug, Serialize)]
pub struct OutlineSection {
  heading: String,
  peeked: Option<String>, // None means header has no follow text (next line is diff header or end of note)
  level: u8,
  line_range: LineRange, // First is line # of section heading
  occurrence: u16,
}

impl OutlineSection {
  fn from(note: &Note, section: &NoteSection, peek_count: u8) -> Self {
    let text = note.content().text_of(section);
    let heading = section.heading();
    let new_line = NEWLINE;
    let mut peeked = None;

    if peek_count > 0 {
      if let Some(sub) = text.strip_prefix(heading) {
        if let Some(sub) = sub.strip_prefix(&new_line) {
          if !sub.is_empty() {
            let sub3 = if let Some(sub2) = sub.strip_suffix(&new_line) {
              sub2
            } else {
              sub
            };

            peeked = Some(
              sub3
                .split(&new_line)
                .take(peek_count as usize)
                .collect::<Vec<_>>()
                .join(&new_line),
            );
          }
        }
      }
    }

    Self {
      heading: section.heading().clone(),
      peeked: peeked,
      level: section.level().clone(),
      line_range: *section.line_range(),
      occurrence: section.occurrence().clone(),
    }
  }
}
