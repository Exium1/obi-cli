use similar::TextDiff;

use crate::{
  cli::Runnable,
  commands::models::{
    args::OpenType,
    replace::{JSONInput, ReplaceCommand},
    section::InputValue,
  },
  core::{
    errors::ObiError,
    file_path::FilePath,
    obsidian,
    output::{Format, SuccessWriteOutput},
  },
  utils::{
    file::{read, read_and_expect_hash, read_stdin_content, write},
    formatting::hash_content,
  },
};

impl Runnable for ReplaceCommand {
  fn run(self) -> Result<(), ObiError> {
    let old: String;
    let new: String;

    if self.text.json_input {
      let stdin = read_stdin_content()?;
      let json_input: JSONInput = match serde_json::from_str(stdin.as_str()) {
        Ok(json) => json,
        Err(_) => return Err(ObiError::JSONInputInvalid()),
      };

      old = json_input.old;
      new = json_input.new;
    } else {
      (old, new) = match (self.text.old, self.text.new) {
        (Some(InputValue::Dash), Some(InputValue::Text(new_s))) => (read_stdin_content()?, new_s),
        (Some(InputValue::Text(old_s)), Some(InputValue::Dash)) => (old_s, read_stdin_content()?),
        (Some(InputValue::Text(old_s)), Some(InputValue::Text(new_s))) => (old_s, new_s),
        _ => return Err(ObiError::JSONInputInvalid()),
      };
    }

    // Check if old is empty
    if old.is_empty() {
      return Err(ObiError::ContentIsEmpty());
    }

    // Check if new is empty and allowed
    if new.is_empty() && !self.safety.allow_empty {
      return Err(ObiError::ContentIsEmpty());
    }

    // Get vault path and target file path (defaults to active)
    let FilePath {
      relative: path_relative,
      absolute: path_absolute,
    } = FilePath::new(self.note.path.as_ref(), self.note.name.as_ref())?;

    // Get note contents using absolute path
    let (read_output, hash_old) =
      read_and_expect_hash(&path_absolute, self.safety.expected_hash.as_ref())?;

    // Get new string with replaced content
    let updated_content = update_by_match(
      &read_output,
      &old,
      &new,
      self.matching.occurrence,
      self.matching.all,
    )?;
    let hash_new = hash_content(&updated_content);

    // If dry run, format output
    if !self.safety.dry_run {
      // Write
      write(&path_absolute, &updated_content)?;
      let verify_write = read(&path_absolute)?;
      if hash_new != hash_content(&verify_write) {
        return Err(ObiError::ContentHashUnexpected(hash_new));
      }
    }

    // Create diff only if it will be displayed.
    if self.output.format.is_some() || self.safety.dry_run {
      // Generate diff
      let diff = TextDiff::from_lines(&read_output, &updated_content);
      let diff_output = diff
        .unified_diff()
        .context_radius(self.safety.context) // Hides all unchanged lines
        .to_string();
      let hash_output = if self.safety.dry_run {
        hash_old
      } else {
        hash_new
      };

      if let Some(f) = self.output.format {
        let write_output = SuccessWriteOutput::new(
          "ok".to_string(),
          &path_relative,
          hash_output,
          "replace".to_string(),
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
      obsidian::open(open_type.eq(&OpenType::New), &path_relative)?;
    }

    Ok(())
  }
}

fn update_by_match(
  original: &String,
  old: &String,
  new: &String,
  occurrence: Option<usize>,
  all: bool,
) -> Result<String, ObiError> {
  let mut result = original.to_string();
  let count = result.matches(old).count();
  let anchor_ambiguous_error = ObiError::AnchorAmbiguous {
    anchor: old.into(),
    count: count,
  };
  let anchor_missing_error = ObiError::AnchorNotFound();

  if let Some(n) = occurrence {
    if let Some(nth) = n.checked_sub(1) {
      if let Some((idx, matched)) = result.match_indices(old).nth(nth) {
        result.replace_range(idx..idx + matched.len(), new);
      } else {
        return Err(anchor_missing_error);
      }
    } else {
      return Err(anchor_ambiguous_error);
    }
  } else if all {
    result = result.replace(old, new);
  } else {
    let count = result.matches(old).count();

    if count > 1 {
      return Err(anchor_ambiguous_error);
    } else if count == 0 {
      return Err(anchor_missing_error);
    }

    result = result.replacen(old, new, 1);
  }

  Ok(result)
}
