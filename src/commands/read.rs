use std::{
  io::{self, IsTerminal},
  ops::RangeInclusive,
};

use crate::{
  cli::Runnable,
  commands::models::read::ReadCommand,
  core::{
    errors::ObiError,
    note::{Access, Note},
    output::{Format, SuccessReadOutput},
  },
  utils::formatting::{
    add_line_numbers, extract_section, get_line_slice, heading_match_count, parse_line_range,
  },
};

impl Runnable for ReadCommand {
  fn run(self) -> Result<(), ObiError> {
    let note = Note::new(self.note, Access::Read)?;
    let path_relative = note.path().relative();
    let note_text = note.content().text();

    let owned_section: String; // Holds ownership in the outer scope
    let parsed_content: &String; // Your existing default
    let line_range: RangeInclusive<usize>;

    if let Some(heading) = self.part.heading {
      // Verify heading match count is valid
      let matches = heading_match_count(note_text, &heading);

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

      // Convert 1 based index to 0 based
      let nth_occurrence = self.matching.occurrence.unwrap_or(1).saturating_sub(1);

      if let Some((section, lr)) = extract_section(
        note_text,
        &heading,
        nth_occurrence,
        true,
        self.matching.subsections,
      ) {
        owned_section = section;
        parsed_content = &owned_section;
        line_range = lr;
      } else {
        return Err(ObiError::HeadingNotFound(heading));
      }
    } else if let Some(line) = self.part.line {
      // Calculate line range for `line` arg
      if let Some(lr) = parse_line_range(&line) {
        let total_lines = note_text.split(note.new_line_type()).count();

        if lr.end() > &total_lines {
          return Err(ObiError::LineOutOfRange {
            start: *(lr.start()),
            end: *(lr.end()),
            total: total_lines,
          });
        }

        owned_section = get_line_slice(note_text, &lr);
        parsed_content = &owned_section;
        line_range = lr;
      } else {
        return Err(ObiError::InvalidLine {
          input: line,
          reason: "line or line range could not be parsed".into(),
        });
      }
    } else {
      parsed_content = note_text;
      line_range = 1..=parsed_content.split(note.new_line_type()).count();
    }

    // Format or number output
    if let Some(f) = self.output.format {
      // Get some additional info for formatting
      let read_output = SuccessReadOutput::new(
        "ok".to_string(),
        path_relative,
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
