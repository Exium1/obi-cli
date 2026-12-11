use std::{
  cmp,
  collections::HashMap,
  io::{self, IsTerminal},
  ops::RangeInclusive,
};

use serde::Serialize;

use crate::{
  cli::Runnable,
  commands::models::outline::OutlineCommand,
  core::{
    errors::ObiError,
    file_path::FilePath,
    output::{Format, SuccessOutlineOutput},
  },
  utils::{file::read_and_hash, formatting::new_line_type},
};

impl Runnable for OutlineCommand {
  fn run(self) -> Result<(), ObiError> {
    // Get file paths
    let FilePath {
      relative: path_relative,
      absolute: path_absolute,
    } = FilePath::new(self.note.path.as_ref(), self.note.name.as_ref())?;

    // Get note contents using absolute path
    let (read_output, hash) = read_and_hash(&path_absolute)?;
    let headings = outline_content(&read_output, self.peek);

    if let Some(f) = self.output.format {
      let output = SuccessOutlineOutput::new(&path_relative, hash, headings);

      if let Some(output_formatted) = output.format_to(&f) {
        print!("{:}", output_formatted);
      } else {
        return Err(ObiError::OutputFormatFailure(
          format!("{:?}", f),
          format!("{:?}", output),
        ));
      }
    } else {
      let mut width = headings
        .iter()
        .max_by(|x, y| x.heading.chars().count().cmp(&y.heading.chars().count()))
        .map_or(20, |s| s.heading.chars().count());

      width = cmp::min(width, 100);

      for (i, section) in headings.iter().enumerate() {
        print!(
          "{0:<width$}\t({3}) [L{1}-{2}]",
          section.heading,
          section.line_range.start(),
          section.line_range.end(),
          section.occurrence
        );

        if let Some(peeked) = &section.peeked {
          println!();
          print!("{0}", peeked);
        }

        if !i.eq(&(headings.len() - 1)) {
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
pub struct SectionMeta {
  heading: String,
  peeked: Option<String>,
  level: u8,
  line_range: RangeInclusive<usize>, // First is line # of section heading
  occurrence: usize,
}

fn outline_content(content: &String, peek: u8) -> Vec<SectionMeta> {
  let mut section_meta_list: Vec<SectionMeta> = Vec::new();
  let mut headings_count: HashMap<String, usize> = HashMap::new();
  let mut section_line_start = 1;
  let mut section_line_end = 0;
  let mut fenced = false;
  let mut quoted = false;
  let mut peeked = 0;
  let new_line = new_line_type(content);
  let mut peeked_content: Vec<String> = Vec::new();

  for (i, line) in content.split(&new_line).enumerate() {
    let trimmed = line.trim_start();
    let hashes = trimmed.chars().take_while(|&c| c == '#').count();
    let is_heading = hashes > 0 && trimmed.chars().nth(hashes) == Some(' ');

    if trimmed.starts_with("```") {
      fenced = !fenced;
    } else if !fenced {
      if trimmed.starts_with('>') {
        quoted = !quoted;
      } else if is_heading {
        // Clean up prev line section's line end
        if let Some(prev) = section_meta_list.last_mut() {
          prev.line_range = section_line_start..=i;
          if peeked_content.len() > 0 {
            prev.peeked = Some(peeked_content.join(&new_line));
            peeked_content = Vec::new();
          }
        }

        *headings_count.entry(trimmed.to_string()).or_insert(0) += 1;
        section_line_start = i + 1;

        let section_meta = SectionMeta {
          heading: trimmed.to_string(),
          peeked: None,
          level: hashes as u8,
          line_range: section_line_start..=section_line_start,
          occurrence: *headings_count.get(trimmed).unwrap_or(&0),
        };

        section_meta_list.push(section_meta);
        peeked = peek + 1;
      }
    }

    if peeked > 0 {
      if peeked != peek + 1 {
        peeked_content.push(line.to_string());
      }
      peeked -= 1;
    }

    section_line_end = i + 1;
  }

  // Clean up prev line section's line end
  if let Some(prev) = section_meta_list.last_mut() {
    prev.line_range = section_line_start..=section_line_end;
    if peeked_content.len() > 0 {
      prev.peeked = Some(peeked_content.join(&new_line));
    }
  }

  section_meta_list
}
