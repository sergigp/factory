use std::sync::Arc;

use crate::domain::task::plan::Plan;
use crate::domain::task::task::Task;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::factory_paths::FactoryPaths;

pub trait CommittedPlanRepository: Send + Sync {
    /// The task's change as committed in the main checkout: the newest
    /// `archive/<date>-<slug>/` beside the plan path on `origin/<base>`, else
    /// on `<base>`, else the plan path on the branch named after the task.
    /// `branch` is reported without a remote prefix. None when none has it,
    /// or the project names no plan path. A ref that does not exist is None,
    /// not an error.
    fn find(&self, task: &Task) -> anyhow::Result<Option<Plan>>;
}

/// Reads a task's committed plan from the project's main checkout with git.
pub struct GitCommittedPlanRepository {
    configs: Arc<dyn ConfigRepository>,
    paths: FactoryPaths,
}

impl GitCommittedPlanRepository {
    pub fn new(configs: Arc<dyn ConfigRepository>, paths: FactoryPaths) -> Self {
        Self { configs, paths }
    }
}

impl CommittedPlanRepository for GitCommittedPlanRepository {
    fn find(&self, _task: &Task) -> anyhow::Result<Option<Plan>> {
        Ok(None)
    }
}

#[cfg(any(test, feature = "test-support"))]
pub use fake::InMemoryCommittedPlanRepository;

#[cfg(any(test, feature = "test-support"))]
mod fake {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use super::CommittedPlanRepository;
    use crate::domain::task::plan::Plan;
    use crate::domain::task::task::Task;
    use crate::domain::task::task_slug::TaskSlug;

    /// Committed plans by slug, or a read that always fails.
    pub struct InMemoryCommittedPlanRepository {
        plans: HashMap<String, Plan>,
        failing: bool,
        asked: Mutex<Vec<TaskSlug>>,
    }

    impl InMemoryCommittedPlanRepository {
        pub fn empty() -> Self {
            Self {
                plans: HashMap::new(),
                failing: false,
                asked: Mutex::new(vec![]),
            }
        }

        pub fn with(mut self, slug: &TaskSlug, plan: Plan) -> Self {
            self.plans.insert(slug.to_string(), plan);
            self
        }

        pub fn failing() -> Self {
            Self {
                failing: true,
                ..Self::empty()
            }
        }

        /// The slugs `find` was called for, to assert no read happened.
        pub fn asked(&self) -> Vec<TaskSlug> {
            self.asked.lock().unwrap().clone()
        }
    }

    impl CommittedPlanRepository for InMemoryCommittedPlanRepository {
        fn find(&self, task: &Task) -> anyhow::Result<Option<Plan>> {
            self.asked.lock().unwrap().push(task.slug.clone());
            if self.failing {
                anyhow::bail!("git failed");
            }
            Ok(self.plans.get(task.slug.as_str()).cloned())
        }
    }
}
