use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::question::question::Question;
use crate::domain::task::task_slug::TaskSlug;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionOptionView {
    pub key: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionView {
    pub id: String,
    pub phase: String,
    pub question: String,
    pub context: Option<String>,
    pub options: Vec<QuestionOptionView>,
    pub recommendation: String,
    pub status: String,
    pub answer: Option<String>,
}

/// A task's questions, in the order asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionListView {
    pub slug: String,
    /// How many questions wait for a human.
    pub open: usize,
    pub questions: Vec<QuestionView>,
}

const OPEN: &str = "open";

impl From<Question> for QuestionView {
    fn from(question: Question) -> Self {
        Self {
            id: question.id.to_string(),
            phase: question.phase.to_string(),
            question: question.question,
            context: question.context,
            options: question
                .options
                .into_iter()
                .map(|option| QuestionOptionView {
                    key: option.key,
                    text: option.text,
                })
                .collect(),
            recommendation: question.recommendation,
            status: question.status.to_string(),
            answer: question.answer,
        }
    }
}

impl QuestionListView {
    pub fn new(slug: &TaskSlug, questions: Vec<Question>) -> Self {
        Self {
            slug: slug.to_string(),
            open: questions
                .iter()
                .filter(|question| question.is_open())
                .count(),
            questions: questions.into_iter().map(QuestionView::from).collect(),
        }
    }

    /// Only the questions that wait for a human.
    pub fn only_open(self) -> Self {
        Self {
            questions: self
                .questions
                .into_iter()
                .filter(|question| question.status == OPEN)
                .collect(),
            ..self
        }
    }

    fn count(&self) -> String {
        match (self.questions.len(), self.open) {
            (0, _) => "no questions".to_string(),
            (1, 0) => "1 question, none open".to_string(),
            (1, _) => "1 question, open".to_string(),
            (total, 0) => format!("{total} questions, none open"),
            (total, open) => format!("{total} questions, {open} open"),
        }
    }
}

impl QuestionView {
    /// The answer in words: an option's text when the answer is its letter.
    fn answer_in_words(&self, answer: &str) -> String {
        self.options
            .iter()
            .find(|option| option.key == answer)
            .map(|option| format!("{answer}) {}", option.text))
            .unwrap_or_else(|| answer.to_string())
    }

    fn fmt_options(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.options.iter().try_for_each(|option| {
            let mark = if option.key == self.recommendation {
                "  <- recommended"
            } else {
                ""
            };
            writeln!(f, "         {}) {}{mark}", option.key, option.text)
        })
    }

    /// An open question with options already shows its recommendation on
    /// the option; an open-ended one says it here.
    fn fmt_outcome(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.status.as_str(), &self.answer) {
            (OPEN, _) if self.options.is_empty() => {
                writeln!(f, "       recommended: {}", self.recommendation)
            }
            (OPEN, _) => Ok(()),
            (_, Some(answer)) => writeln!(f, "       answer: {}", self.answer_in_words(answer)),
            (_, None) => writeln!(
                f,
                "       left to the recommendation: {}",
                self.answer_in_words(&self.recommendation)
            ),
        }
    }
}

impl fmt::Display for QuestionView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "  {:<4} [{}, {}]", self.id, self.phase, self.status)?;
        writeln!(f, "       {}", self.question)?;
        if let Some(context) = &self.context {
            writeln!(f, "       why: {context}")?;
        }
        self.fmt_options(f)?;
        self.fmt_outcome(f)
    }
}

impl fmt::Display for QuestionListView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}  {}", self.slug, self.count())?;
        self.questions
            .iter()
            .try_for_each(|question| question.fmt(f))?;
        let open: Vec<String> = self
            .questions
            .iter()
            .filter(|question| question.status == OPEN)
            .map(|question| format!("{}=<answer>", question.id))
            .collect();
        if open.is_empty() {
            return Ok(());
        }
        writeln!(
            f,
            "  answer:  factory answer {} {}",
            self.slug,
            open.join(" ")
        )
    }
}
