use std::ops::RangeInclusive;

use clap::ValueEnum;
use derive_new::new;
use serde::Serialize;
use serde_with::skip_serializing_none;

use crate::{commands::outline::OutlineSection, utils::line_range::LineRange};

#[derive(Debug, Serialize)]

pub struct HeadingOutput {
  level: u8,
  text: String,
  range: RangeInclusive<usize>,
}

#[derive(Debug, Serialize)]

pub struct OutlineOutput {
  frontmatter: String,
  headings: Vec<HeadingOutput>,
}

#[skip_serializing_none]
#[derive(Debug, Serialize, new)]
pub struct SuccessReadOutput<'a> {
  status: String,
  path: &'a String,
  hash: &'a String,
  content: &'a String, // Reference since we don't should clone large files
  lines: &'a LineRange,
  selected_lines: usize,
  outline: Option<OutlineOutput>,
}

#[derive(Debug, Serialize, new)]
pub struct SuccessOutlineOutput<'a> {
  path: &'a String,
  hash: &'a String,
  headings: Vec<OutlineSection>,
}

#[derive(Debug, Serialize, new)]
pub struct SuccessWriteOutput<'a> {
  status: String,
  path: &'a String,
  hash: &'a String,
  command: String,
  dry_run: bool,
  diff: String,
}

#[derive(ValueEnum, Clone, Debug)]
pub enum FormatType {
  Json,
  Yaml,
  Toml,
}

pub trait Format {
  fn format_to(&self, f: &FormatType) -> Option<String>;
}

impl Format for SuccessReadOutput<'_> {
  fn format_to(&self, f: &FormatType) -> Option<String> {
    match f {
      FormatType::Json => serde_json::to_string_pretty(&self).ok(),
      FormatType::Yaml => serde_yaml_ng::to_string(&self).ok(),
      FormatType::Toml => toml::to_string_pretty(&self).ok(),
    }
  }
}

impl Format for SuccessWriteOutput<'_> {
  fn format_to(&self, f: &FormatType) -> Option<String> {
    match f {
      FormatType::Json => serde_json::to_string_pretty(&self).ok(),
      FormatType::Yaml => serde_yaml_ng::to_string(&self).ok(),
      FormatType::Toml => toml::to_string_pretty(&self).ok(),
    }
  }
}

impl Format for SuccessOutlineOutput<'_> {
  fn format_to(&self, f: &FormatType) -> Option<String> {
    match f {
      FormatType::Json => serde_json::to_string_pretty(&self).ok(),
      FormatType::Yaml => serde_yaml_ng::to_string(&self).ok(),
      FormatType::Toml => toml::to_string_pretty(&self).ok(),
    }
  }
}
