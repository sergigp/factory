use std::fs;

use anyhow::Context;

use crate::domain::question::question::Question;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::shared::factory_paths::FactoryPaths;

pub trait QuestionRepository: Send + Sync {
    /// Every question the task asked, in the order asked.
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<Question>>;
    /// Adds the question, or replaces the one with its id.
    fn save(&self, slug: &TaskSlug, question: &Question) -> anyhow::Result<()>;
}

/// Stores a task's questions as `questions.json` next to its record.
pub struct FileQuestionRepository {
    paths: FactoryPaths,
}

impl FileQuestionRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl QuestionRepository for FileQuestionRepository {
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<Question>> {
        let path = self.paths.questions_file(slug);
        if !path.exists() {
            return Ok(vec![]);
        }
        let content = fs::read_to_string(&path)
            .with_context(|| format!("could not read {}", path.display()))?;
        serde_json::from_str(&content)
            .with_context(|| format!("could not parse {}", path.display()))
    }

    /// Writes to a temporary file and renames it, so a reader watching the
    /// file never sees it half written.
    fn save(&self, slug: &TaskSlug, question: &Question) -> anyhow::Result<()> {
        let mut questions: Vec<Question> = self
            .list(slug)?
            .into_iter()
            .filter(|existing| existing.id != question.id)
            .chain([question.clone()])
            .collect();
        questions.sort_by_key(|question| question.id);

        let dir = self.paths.task_dir(slug);
        fs::create_dir_all(&dir).with_context(|| format!("could not create {}", dir.display()))?;
        let path = self.paths.questions_file(slug);
        let temporary = path.with_extension("json.tmp");
        let content =
            serde_json::to_string_pretty(&questions).context("could not serialise questions")?;
        fs::write(&temporary, content)
            .with_context(|| format!("could not write {}", temporary.display()))?;
        fs::rename(&temporary, &path)
            .with_context(|| format!("could not replace {}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::question::question_id::QuestionId;
    use crate::domain::question::question_option::QuestionOption;
    use crate::domain::question::question_status::QuestionStatus;
    use crate::domain::task::phase::Phase;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_list_the_saved_questions_in_the_order_asked() {
        let dir = TestFactoryDir::new();
        let repository = FileQuestionRepository::new(dir.paths());

        repository.save(&slug(), &question("Q2")).unwrap();
        repository.save(&slug(), &question("Q1")).unwrap();

        assert_eq!(
            repository.list(&slug()).unwrap(),
            vec![question("Q1"), question("Q2")]
        );
    }

    #[test]
    fn it_should_replace_a_question_saved_again() {
        let dir = TestFactoryDir::new();
        let repository = FileQuestionRepository::new(dir.paths());
        let answered = Question {
            status: QuestionStatus::Answered,
            answer: Some("b".to_string()),
            ..question("Q1")
        };
        repository.save(&slug(), &question("Q1")).unwrap();
        repository.save(&slug(), &question("Q2")).unwrap();

        repository.save(&slug(), &answered).unwrap();

        assert_eq!(
            repository.list(&slug()).unwrap(),
            vec![answered, question("Q2")]
        );
    }

    #[test]
    fn it_should_store_a_question_in_the_documented_shape() {
        let dir = TestFactoryDir::new();
        let repository = FileQuestionRepository::new(dir.paths());

        repository.save(&slug(), &question("Q1")).unwrap();

        assert_eq!(
            fs::read_to_string(dir.paths().questions_file(&slug())).unwrap(),
            r#"[
  {
    "id": "Q1",
    "phase": "planning",
    "question": "What happens to a todo that is already done?",
    "context": "It decides the exit code scripts rely on.",
    "options": [
      {
        "key": "a",
        "text": "no-op, exit 0"
      },
      {
        "key": "b",
        "text": "error, exit 1"
      }
    ],
    "recommendation": "a",
    "status": "open",
    "answer": null
  }
]"#
        );
    }

    #[test]
    fn it_should_list_nothing_for_a_task_without_questions() {
        let dir = TestFactoryDir::new();
        let repository = FileQuestionRepository::new(dir.paths());

        assert_eq!(repository.list(&slug()).unwrap(), vec![]);
    }

    fn slug() -> TaskSlug {
        TaskSlug::new("add-due-dates").unwrap()
    }

    fn question(id: &str) -> Question {
        Question {
            id: QuestionId::new(id).unwrap(),
            phase: Phase::Planning,
            question: "What happens to a todo that is already done?".to_string(),
            context: Some("It decides the exit code scripts rely on.".to_string()),
            options: QuestionOption::lettered(vec![
                "no-op, exit 0".to_string(),
                "error, exit 1".to_string(),
            ]),
            recommendation: "a".to_string(),
            status: QuestionStatus::Open,
            answer: None,
        }
    }
}
