use std::fmt;

use serde::Serialize;

use super::error::ApiError;
use crate::domain::shared::errors::INTERNAL;
use crate::views::advance_view::AdvanceView;
use crate::views::config_view::ConfigView;
use crate::views::finding_view::{FindingListView, FindingView};
use crate::views::gate_view::GateView;
use crate::views::history_view::HistoryView;
use crate::views::init_view::InitView;
use crate::views::instructions_view::InstructionsView;
use crate::views::log_view::{LogListView, LogView};
use crate::views::plan_view::PlanView;
use crate::views::project_board_view::ProjectBoardListView;
use crate::views::project_view::ProjectListView;
use crate::views::question_view::{QuestionListView, QuestionView};
use crate::views::remove_view::RemoveView;
use crate::views::task_view::{TaskListView, TaskView};

/// What a command or a query answers with: one of the views. As JSON and
/// as text it is the view itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Reply {
    Init(InitView),
    Task(TaskView),
    Removed(RemoveView),
    Advance(AdvanceView),
    Question(QuestionView),
    Questions(QuestionListView),
    Finding(FindingView),
    Findings(FindingListView),
    Projects(ProjectListView),
    Config(ConfigView),
    Tasks(TaskListView),
    Board(ProjectBoardListView),
    History(HistoryView),
    Gate(GateView),
    Instructions(InstructionsView),
    Plan(PlanView),
    Logs(LogListView),
    Log(LogView),
}

/// Lets a view become a reply, a caller that knows which view its verb
/// answers with take it back out, and a reply print as its view.
macro_rules! views {
    ($($variant:ident($view:ty)),+ $(,)?) => {
        $(
            impl From<$view> for Reply {
                fn from(view: $view) -> Self {
                    Self::$variant(view)
                }
            }

            impl TryFrom<Reply> for $view {
                type Error = ApiError;

                fn try_from(reply: Reply) -> Result<Self, ApiError> {
                    match reply {
                        Reply::$variant(view) => Ok(view),
                        other => Err(ApiError::new(
                            INTERNAL,
                            format!("unexpected reply: {other:?}"),
                        )),
                    }
                }
            }
        )+

        impl fmt::Display for Reply {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    $(Self::$variant(view) => fmt::Display::fmt(view, f),)+
                }
            }
        }
    };
}

views!(
    Init(InitView),
    Task(TaskView),
    Removed(RemoveView),
    Advance(AdvanceView),
    Question(QuestionView),
    Questions(QuestionListView),
    Finding(FindingView),
    Findings(FindingListView),
    Projects(ProjectListView),
    Config(ConfigView),
    Tasks(TaskListView),
    Board(ProjectBoardListView),
    History(HistoryView),
    Gate(GateView),
    Instructions(InstructionsView),
    Plan(PlanView),
    Logs(LogListView),
    Log(LogView),
);
