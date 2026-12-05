/// Where a comment of a pull request was written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentKind {
    /// On a line of a file, in a thread.
    Inline,
    /// In the pull request's conversation.
    Conversation,
    /// The summary of a review.
    Review,
}

impl CommentKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CommentKind::Inline => "inline",
            CommentKind::Conversation => "conversation",
            CommentKind::Review => "review",
        }
    }
}
