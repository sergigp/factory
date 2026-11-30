use serde::{Deserialize, Serialize};

use super::errors::QuestionError;
use super::question_draft::QuestionDraft;
use super::question_id::QuestionId;
use super::question_option::QuestionOption;
use super::question_status::QuestionStatus;
use crate::domain::shared::errors::ValidationError;
use crate::domain::task::phase::Phase;

const MAX_OPTIONS: usize = 26;

/// Something an agent cannot decide on its own, asked to a human, and the
/// answer it got. A task keeps every question it ever asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub id: QuestionId,
    /// The phase the task was in when it asked.
    pub phase: Phase,
    pub question: String,
    /// Why it matters and which decision it unlocks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// The answers offered. Empty for an open-ended question.
    #[serde(default)]
    pub options: Vec<QuestionOption>,
    /// The letter of the option the agent would choose, or its own answer
    /// when the question offers none.
    pub recommendation: String,
    pub status: QuestionStatus,
    /// An option's letter, or the human's own words.
    pub answer: Option<String>,
}

impl Question {
    /// An agent asks. Every question comes with what the agent would do, so
    /// a human can accept it in one move, or leave it to the agent.
    pub fn ask(id: QuestionId, phase: Phase, draft: QuestionDraft) -> Result<Self, QuestionError> {
        if !phase.accepts_needs_human() {
            return Err(QuestionError::NotAskable(phase));
        }
        let options = offered(draft.options)?;
        Ok(Self {
            id,
            phase,
            question: required(draft.question, "text")?,
            context: given(draft.context),
            recommendation: recommended(draft.recommendation, &options)?,
            options,
            status: QuestionStatus::Open,
            answer: None,
        })
    }

    /// The question with that id among a task's questions.
    pub fn find_in(questions: &[Question], id: QuestionId) -> Result<Self, QuestionError> {
        questions
            .iter()
            .find(|question| question.id == id)
            .cloned()
            .ok_or(QuestionError::NotFound(id))
    }

    /// A human answers, with an option's letter or in their own words.
    pub fn answer(self, answer: String) -> Result<Self, QuestionError> {
        if !self.is_open() {
            return Err(QuestionError::NotOpen {
                id: self.id,
                status: self.status,
            });
        }
        let answer = given(Some(answer))
            .ok_or_else(|| ValidationError(format!("the answer to {} cannot be empty", self.id)))?;
        Ok(Self {
            status: QuestionStatus::Answered,
            answer: Some(answer),
            ..self
        })
    }

    /// A human resumed the task without answering: an open question is left
    /// to the agent's recommendation.
    pub fn left_to_recommendation(self) -> Self {
        if !self.is_open() {
            return self;
        }
        Self {
            status: QuestionStatus::Defaulted,
            ..self
        }
    }

    pub fn is_open(&self) -> bool {
        self.status == QuestionStatus::Open
    }
}

fn offered(texts: Vec<String>) -> Result<Vec<QuestionOption>, QuestionError> {
    let texts = texts
        .into_iter()
        .map(|text| required(text, "option"))
        .collect::<Result<Vec<String>, ValidationError>>()?;
    match texts.len() {
        1 => Err(QuestionError::SingleOption),
        count if count > MAX_OPTIONS => Err(QuestionError::TooManyOptions),
        _ => Ok(QuestionOption::lettered(texts)),
    }
}

fn recommended(
    recommendation: String,
    options: &[QuestionOption],
) -> Result<String, QuestionError> {
    let recommendation = required(recommendation, "recommendation")?;
    if options.is_empty() || options.iter().any(|option| option.key == recommendation) {
        return Ok(recommendation);
    }
    Err(QuestionError::UnknownRecommendation {
        given: recommendation,
        available: options
            .iter()
            .map(|option| option.key.as_str())
            .collect::<Vec<_>>()
            .join(", "),
    })
}

fn given(text: Option<String>) -> Option<String> {
    text.map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn required(text: String, field: &str) -> Result<String, ValidationError> {
    given(Some(text))
        .ok_or_else(|| ValidationError(format!("a question's {field} cannot be empty")))
}
