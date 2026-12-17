use log::{debug, info};

use crate::{
  cli::Runnable,
  commands::models::{
    args::OpenType,
    section::{SectionCommand, SectionMode, SectionSubCommands, SharedSectionCommand},
  },
  core::{
    errors::ObiError,
    note::note::{Access, Note},
    obsidian,
    output::{Format, SuccessWriteOutput},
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

    let content_in = self.content.parse(self.safety.allow_empty)?;

    // Verify heading match count is valid
    let heading = &self.heading;
    let matches = note.content().outline().matches(heading);

    if matches == 0 {
      return Err(ObiError::AnchorNotFound());
    } else if matches > 1 && self.matching.occurrence.is_none() {
      return Err(ObiError::AnchorAmbiguous {
        anchor: self.heading,
        count: matches,
      });
    }

    let occurrence = self.matching.occurrence.unwrap_or(1);
    let mut section_editor = note
      .section_editor(&heading, occurrence)
      .ok_or(ObiError::HeadingNotFound(heading.clone()))?;

    match mode {
      SectionMode::Append => section_editor.append(&content_in, self.inline)?,
      SectionMode::Prepend => section_editor.prepend(&content_in, self.inline)?,
      SectionMode::Replace => section_editor.replace(&content_in)?,
    }

    let mut diff_output: Option<String> = None;

    if self.output.format.is_some() || self.safety.dry_run {
      diff_output = Some(note.diff_string()?);
    }

    if !self.safety.dry_run {
      note.write()?;
    }

    // Create diff only if it will be displayed.
    if self.output.format.is_some() || self.safety.dry_run {
      let hash_output = note.hash();

      if let Some(f) = self.output.format {
        let write_output = SuccessWriteOutput::new(
          "ok".to_string(),
          note.path().relative(),
          &hash_output,
          "section".to_string(),
          self.safety.dry_run,
          diff_output.unwrap(),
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
        println!("{}", diff_output.unwrap());
      }
    } else {
      print!("{}", note.content().hash())
    }

    // Open in tab or newtab if applicable
    if let Some(open_type) = self.output.open {
      obsidian::open(open_type.eq(&OpenType::New), note.path().relative())?;
    }

    Ok(())
  }
}
