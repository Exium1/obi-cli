use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LineRange {
  pub start: usize,
  pub end: usize,
}

impl LineRange {
  pub fn from(start: usize, end: usize) -> Self {
    Self { start, end }
  }

  pub fn contains(&self, value: usize) -> bool {
    self.end >= value && value >= self.start
  }

  pub fn count(&self) -> usize {
    (self.end - self.start) + 1
  }
}

impl From<(usize, usize)> for LineRange {
  fn from(value: (usize, usize)) -> Self {
    LineRange {
      start: value.0,
      end: value.1,
    }
  }
}
