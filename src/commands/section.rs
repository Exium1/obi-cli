use std::ops::RangeInclusive;

use log::debug;
use similar::TextDiff;

use crate::{
  cli::Runnable,
  commands::{
    models::{
      args::OpenType,
      section::{
        InputValue, SectionCommand, SectionMode, SectionSubCommands, SharedSectionCommand,
      },
    },
    read::{extract_section, heading_match_count},
  },
  core::{
    errors::ObiError,
    file_path::FilePath,
    obsidian::obsidian_open,
    output::{Format, SuccessWriteOutput},
  },
  utils::{
    file::{read_and_expect_hash, read_stdin_content, write_and_verify_hash},
    formatting::{hash_content, new_line_type},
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
    // Get content from std in
    let content = get_input(self.content, self.safety.allow_empty)?;

    // Get file paths
    let FilePath {
      relative: path_relative,
      absolute: path_absolute,
    } = FilePath::new(self.note.path.as_ref(), self.note.name.as_ref())?;

    // Fetch content from note file & check expected hash
    let read_output = read_and_expect_hash(&path_absolute, self.safety.expected_hash.as_ref())?;

    // Verify heading match count is valid
    let matches = heading_match_count(&read_output, &self.heading);

    if matches == 0 {
      return Err(ObiError::AnchorNotFound());
    } else if matches > 1 && self.occurrence.is_none() || matches < self.occurrence.unwrap_or(1) {
      return Err(ObiError::AnchorAmbiguous {
        anchor: self.heading,
        count: matches,
      });
    }

    // Get section's line range from existing function
    // Convert 1 based index to 0 based
    let nth_occurrence = self.occurrence.unwrap_or(1).saturating_sub(1);
    let section_content: String;
    let destination_range: RangeInclusive<usize>;

    if let Some((section, lr)) = extract_section(&read_output, &self.heading, nth_occurrence, false)
    {
      section_content = section;
      destination_range = lr;
    } else {
      return Err(ObiError::HeadingNotFound(self.heading));
    }

    debug!("read_output: {:?}\n", read_output);
    debug!("input content: {:?}\n", content);
    debug!("content: {:?}\n", section_content);

    let new_line = new_line_type(&section_content);

    let new_section_content = match mode {
      SectionMode::Append => section_content + &new_line + &content,
      SectionMode::Prepend => content + &new_line + &section_content,
      SectionMode::Replace => content,
    };

    debug!(
      "destination_range: {:?}, len: {:?}\n",
      destination_range,
      destination_range.clone().count()
    );
    debug!("new_section_content: {:?}\n", new_section_content);

    let updated_content = update_lines(&read_output, &new_section_content, &destination_range);
    let updated_hash = hash_content(&updated_content);

    debug!("updated_content: {:?}\n", updated_content);

    // Replace lines with new content
    if !self.safety.dry_run {
      write_and_verify_hash(&path_absolute, &updated_content, &updated_hash)?;
    }

    // Create diff only if it will be displayed.
    if self.output.format.is_some() || self.safety.dry_run {
      // Generate diff
      let diff = TextDiff::from_lines(&read_output, &updated_content);
      let diff_output = diff
        .unified_diff()
        .context_radius(self.safety.context) // Hides all unchanged lines
        .to_string();

      if let Some(f) = self.output.format {
        let write_output = SuccessWriteOutput::new(
          "ok".to_string(),
          &path_relative,
          updated_hash,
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
      obsidian_open(open_type.eq(&OpenType::New), &path_relative)?;
    }

    Ok(())
  }
}

pub fn update_lines(original: &String, content: &String, lines: &RangeInclusive<usize>) -> String {
  let new_line = new_line_type(original);
  let mut line_iter = original.split(&new_line);

  let first = line_iter
    .by_ref()
    .take(lines.start().clone() - 1)
    .collect::<Vec<_>>()
    .join(&new_line);

  let skip_count = lines.clone().count();
  if skip_count > 0 {
    line_iter.by_ref().take(skip_count).for_each(drop);
  }

  let last = line_iter.collect::<Vec<_>>().join(&new_line);

  first + "\n" + content + "\n" + &last
}

pub fn get_input(input: InputValue, allow_empty: bool) -> Result<String, ObiError> {
  let content = match input {
    InputValue::Dash => read_stdin_content()?,
    InputValue::Text(txt) => txt,
  };

  if content.is_empty() && !allow_empty {
    return Err(ObiError::ContentIsEmpty());
  }

  Ok(content)
}
