use serde::{Deserialize, Serialize};

/// Who wrote a comment or an approval, and whether it is a bot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentAuthor {
    pub login: String,
    pub bot: bool,
}
