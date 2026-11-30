/// A question as an agent asks it, before the factory names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionDraft {
    pub question: String,
    /// Why it matters and which decision it unlocks.
    pub context: Option<String>,
    /// The answers offered, in order. Empty for an open-ended question.
    pub options: Vec<String>,
    /// The letter of the option the agent would choose, or its own answer
    /// when the question offers none.
    pub recommendation: String,
}
