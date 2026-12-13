use crate::utils::formatting::hash_content;

/// Pair of content's text and hash
pub struct ContentPair {
  text: String,
  hash: String,
}

impl ContentPair {
  /// Create a pair of content and its hash
  pub fn new(text: String) -> Self {
    let hash = hash_content(&text);

    ContentPair {
      text: text,
      hash: hash,
    }
  }

  pub fn text(&self) -> &String {
    &self.text
  }

  pub fn hash(&self) -> &String {
    &self.hash
  }
}
