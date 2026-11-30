use serde::{Deserialize, Serialize};

/// One of the answers an agent offers for a question, named by a letter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionOption {
    pub key: String,
    pub text: String,
}

impl QuestionOption {
    /// Options are lettered in the order they are offered: a, b, c, …
    pub fn lettered(texts: Vec<String>) -> Vec<Self> {
        ('a'..='z')
            .zip(texts)
            .map(|(letter, text)| Self {
                key: letter.to_string(),
                text,
            })
            .collect()
    }
}
