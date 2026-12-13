use std::ops::RangeInclusive;

use log::debug;

use crate::{
  cli::Runnable,
  commands::models::{
    args::{InputValue, OpenType},
    section::{SectionCommand, SectionMode, SectionSubCommands, SharedSectionCommand},
  },
  core::{
    errors::ObiError,
    note::{Access, Note},
    obsidian,
    output::{Format, SuccessWriteOutput},
  },
  utils::{
    file::read_stdin_content,
    formatting::{diff_string, extract_section, hash_content, heading_count, update_by_range},
  },
};

impl SectionCommand {
  fn subcommand(self) -> (SectionMode, SharedSectionCommand) {
    match self.mode {
      SectionSubCommands::Append(args) => (SectionMode::Append, args),
      SectionSubCommands::Prepend(args) => (SectionMode::Prepend, args),
      SectionSubCommands::Replace(args) => (SectionMode::Replace, args),
    }
  }
}

impl Runnable for SectionCommand {
  fn run(self) -> Result<(), ObiError> {
    let (mode, subcommand) = self.subcommand();

    subcommand.run(mode)
  }
}

impl SharedSectionCommand {
  fn run(self, mode: SectionMode) -> Result<(), ObiError> {
    let mut note = Note::new(self.note, Access::Write)?;
    note.expect_hash(self.safety.expected_hash.as_ref())?;

    let content = self.content.parse(self.safety.allow_empty)?;
    let text_old = note.content().text();

    // Verify heading match count is valid
    let matches = heading_count(text_old, &self.heading);

    if matches == 0 {
      return Err(ObiError::AnchorNotFound());
    } else if matches > 1 && self.matching.occurrence.is_none() {
      return Err(ObiError::AnchorAmbiguous {
        anchor: self.heading,
        count: matches,
      });
    }

    // Get section's line range from existing function
    // Convert 1 based index to 0 based
    let nth_occurrence = self.matching.occurrence.unwrap_or(1).saturating_sub(1);
    let section_content: String;
    let destination_range: RangeInclusive<usize>;

    if let Some((section, lr)) = extract_section(
      text_old,
      &self.heading,
      nth_occurrence,
      false,
      self.matching.subsections,
    ) {
      section_content = section;
      destination_range = lr;
    } else {
      return Err(ObiError::HeadingNotFound(self.heading));
    }

    debug!("section content:\n{}", section_content);

    let new_line = note.new_line();
    let new_section_content = match mode {
      SectionMode::Append => {
        if self.inline {
          section_content + new_line + &content
        } else {
          section_content + new_line + &content
        }
      }
      SectionMode::Prepend => content + new_line + &section_content,
      SectionMode::Replace => content,
    };

    let text_new = update_by_range(text_old, &new_section_content, &destination_range);
    let text_dry;
    let text_old = if self.safety.dry_run {
      text_old
    } else {
      text_dry = text_old.clone();
      note.write(&text_new)?;
      &text_dry
    };

    // Create diff only if it will be displayed.
    if self.output.format.is_some() || self.safety.dry_run {
      let diff_output = diff_string(&text_old, &text_new);

      let hash_output = if self.safety.dry_run {
        &hash_content(&text_new)
      } else {
        note.content().hash()
      };

      if let Some(f) = self.output.format {
        let write_output = SuccessWriteOutput::new(
          "ok".to_string(),
          note.path().relative(),
          &hash_output,
          "section".to_string(),
          self.safety.dry_run,
          diff_output,
        );

        if let Some(output_formatted) = write_output.format_to(&f) {
          println!("{:}", output_formatted);
        } else {
          return Err(ObiError::OutputFormatFailure(
            format!("{:?}", f),
            format!("{:?}", write_output),
          ));
        }
      } else if self.safety.dry_run {
        println!("{}", diff_output);
      }
    }

    // Open in tab or newtab if applicable
    if let Some(open_type) = self.output.open {
      obsidian::open(open_type.eq(&OpenType::New), note.path().relative())?;
    }

    Ok(())
  }
}

fn combine() -> String {
  // Trim all ending newlines: `section_content.trim_end_matches(new_line)`
  // If prepend or append with no inline, add newline between
  // Do not touch new content formatting (entirely up to user)
  // Inline + replace doesn't do anything
  // Section content is possible empty or only newline (end of file or nothing there)

  "Yo".to_string()
}
