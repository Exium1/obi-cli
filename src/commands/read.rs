use std::{
  io::{self, IsTerminal},
  ops::RangeInclusive,
};

use log::debug;

use crate::{
  cli::Runnable,
  commands::models::read::ReadCommand,
  core::{
    errors::ObiError,
    note::{Access, Note},
    note_section::NoteSection,
    output::{Format, SuccessReadOutput},
  },
  utils::formatting::{add_line_numbers, new_line_type, parse_line_range},
};

impl Runnable for ReadCommand {
  fn run(self) -> Result<(), ObiError> {
    let note = Note::new(self.note, Access::Read)?;
    let parsed_content: &String; // Your existing default
    let line_range: &RangeInclusive<usize>;

    let owned_section: String; // Holds ownership in the outer scope
    let owned_lr: RangeInclusive<usize>; // Holds ownership in the outer scope

    if let Some(heading) = self.part.heading {
      let matches = note.outline().matches(&heading);
      let subsections = self.matching.subsections;

      if matches == 0 {
        return Err(ObiError::AnchorNotFound());
      } else if matches > 1 && self.matching.occurrence.is_none() {
        return Err(ObiError::AnchorAmbiguousNoAllFlag {
          anchor: heading,
          count: matches,
        });
      } else if matches < self.matching.occurrence.unwrap_or(1) {
        return Err(ObiError::MatchOutOfRange {
          n: self.matching.occurrence.unwrap_or(1),
          matches: matches,
        });
      }

      let occurrence = self.matching.occurrence.unwrap_or(1);
      let sections: Vec<&NoteSection>;

      if subsections {
        sections = note
          .outline()
          .get_full(&heading, occurrence)
          .unwrap_or(vec![]);
      } else {
        sections = note
          .outline()
          .get(&heading, occurrence)
          .map_or(vec![], |s| vec![s])
      }

      let combined_text = sections
        .iter()
        .map(|s| s.content().text_auto())
        .collect::<Vec<_>>()
        .join(&new_line_type(note.content().text()));

      owned_section = combined_text;
      parsed_content = &owned_section;
      line_range = sections.first().unwrap().content().line_range();
    } else if let Some(line) = self.part.line {
      // Calculate line range for `line` arg
      if let Some(lr) = parse_line_range(&line) {
        owned_section = note.content().get_lines(&lr)?;
        parsed_content = &owned_section;
        owned_lr = lr;
        line_range = &owned_lr;
      } else {
        return Err(ObiError::InvalidLine {
          input: line,
          reason: "line or line range could not be parsed".into(),
        });
      }
    } else {
      parsed_content = note.content().text();
      line_range = note.content().line_range();
    }

    // Format or number output
    if let Some(f) = self.output.format {
      // Get some additional info for formatting
      let read_output = SuccessReadOutput::new(
        "ok".to_string(),
        note.path().relative(),
        note.content().hash(),
        parsed_content,
        &line_range,
        line_range.end() - line_range.start() + 1,
        None,
      );

      if let Some(output_formatted) = read_output.format_to(&f) {
        print!("{:}", output_formatted);
      } else {
        return Err(ObiError::OutputFormatFailure(
          format!("{:?}", f),
          format!("{:?}", read_output),
        ));
      }
    } else if self.output.numbered {
      print!("{:}", add_line_numbers(&parsed_content, line_range.start()))
    } else {
      print!("{:}", &parsed_content);
    }

    if io::stdout().is_terminal() {
      println!(); // Adds a newline only in an interactive terminal
    }

    Ok(())
  }
}
