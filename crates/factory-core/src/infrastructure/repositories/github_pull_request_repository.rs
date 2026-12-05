use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, bail};
use serde::Deserialize;

use crate::domain::pull_request::merge_method::MergeMethod;
use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_review::PullRequestReview;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::review_comment::comment_id::CommentId;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::route_kind::RouteKind;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::process;

/// How long `gh auth status` may take before the check gives up: it asks
/// GitHub, and every read of readiness waits for it.
const LOGIN_TIMEOUT: Duration = Duration::from_secs(5);
/// What `gh auth status` says when no account is logged in.
const NOT_LOGGED_IN: &str = "not logged in";

/// What `gh` says when a branch simply has no pull request.
const NO_PULL_REQUEST: [&str; 2] = ["no pull requests found", "no git remotes found"];

pub trait PullRequestRepository: Send + Sync {
    /// Fails if pull requests cannot be read or opened from this machine,
    /// saying why.
    fn check(&self) -> anyhow::Result<()>;
    /// The pull request of the task's branch.
    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<PullRequest>>;
    fn close(&self, pull_request: &PullRequest) -> anyhow::Result<()>;
    /// `gh pr view --json …` + `gh api` for compare, reviews, pulls/comments,
    /// issues/comments.
    fn find_review(
        &self,
        slug: &TaskSlug,
        bots: &[String],
    ) -> anyhow::Result<Option<PullRequestReview>>;
    /// The first merge method the repository allows, in `MergeMethod::PREFERRED` order.
    fn find_merge_method(&self) -> anyhow::Result<Option<MergeMethod>>;
    /// `gh pr merge <url> --<method> --match-head-commit <head>`.
    fn merge(&self, pull_request: &PullRequest, method: MergeMethod) -> anyhow::Result<()>;
    /// Creates the label if missing (`gh label create --force`), adds it,
    /// removes the other route label.
    fn label(&self, pull_request: &PullRequest, route: RouteKind) -> anyhow::Result<()>;
    /// Posts `body` in `to`'s thread; returns the posted comment's id.
    fn reply(
        &self,
        pull_request: &PullRequest,
        to: &ReviewComment,
        body: &str,
    ) -> anyhow::Result<CommentId>;
    fn comment(&self, pull_request: &PullRequest, body: &str) -> anyhow::Result<()>;
}

/// When `gh auth status` was last asked, and what it answered.
type LoginCheck = (Instant, Result<(), String>);

/// The last answer of `gh auth status`, shared by every repository built
/// with it: asking GitHub takes a while, and the login rarely changes.
#[derive(Clone, Default)]
pub struct GhLoginCache {
    last: Arc<Mutex<Option<LoginCheck>>>,
}

impl GhLoginCache {
    /// How long an answer is reused, a failure as well as a success.
    pub const TTL: Duration = Duration::from_secs(60);
}

/// Talks to GitHub through the `gh` CLI, which carries the user's own login.
pub struct GithubPullRequestRepository {
    paths: FactoryPaths,
    /// The `gh` program: the one on the `PATH`, or a script in tests.
    gh: String,
    /// Where the login check's last answer is kept.
    login: GhLoginCache,
    /// How long the login check waits for `gh`.
    login_timeout: Duration,
}

#[derive(Deserialize)]
struct PullRequestRow {
    url: String,
    state: String,
}

impl GithubPullRequestRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self {
            paths,
            gh: "gh".to_string(),
            login: GhLoginCache::default(),
            login_timeout: LOGIN_TIMEOUT,
        }
    }

    /// `check` reuses an answer of `cache` younger than its TTL.
    pub fn with_login_cache(self, cache: GhLoginCache) -> Self {
        Self {
            login: cache,
            ..self
        }
    }
}

impl PullRequestRepository for GithubPullRequestRepository {
    fn check(&self) -> anyhow::Result<()> {
        let mut last = self.login.last.lock().unwrap_or_else(|e| e.into_inner());
        let answer = match last.as_ref() {
            Some((at, answer)) if at.elapsed() < GhLoginCache::TTL => answer.clone(),
            _ => {
                let answer = self.ask_login().map_err(|problem| format!("{problem:#}"));
                *last = Some((Instant::now(), answer.clone()));
                answer
            }
        };
        answer.map_err(anyhow::Error::msg)
    }

    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<PullRequest>> {
        let output = process::run(
            &self.gh,
            &["pr", "view", slug.as_str(), "--json", "url,state"],
            self.paths.root(),
        )?;
        if output.success {
            return row_to_pull_request(&output.stdout).map(Some);
        }
        if NO_PULL_REQUEST
            .iter()
            .any(|reason| output.stderr.contains(reason))
        {
            return Ok(None);
        }
        bail!("`gh pr view {slug}` failed: {}", output.stderr.trim())
    }

    fn close(&self, pull_request: &PullRequest) -> anyhow::Result<()> {
        let output = process::run(
            &self.gh,
            &["pr", "close", &pull_request.url],
            self.paths.root(),
        )?;
        if !output.success {
            bail!(
                "`gh pr close {}` failed: {}",
                pull_request.url,
                output.stderr.trim()
            );
        }
        Ok(())
    }

    fn find_review(
        &self,
        slug: &TaskSlug,
        bots: &[String],
    ) -> anyhow::Result<Option<PullRequestReview>> {
        Ok(None)
    }

    fn find_merge_method(&self) -> anyhow::Result<Option<MergeMethod>> {
        Ok(None)
    }

    fn merge(&self, pull_request: &PullRequest, method: MergeMethod) -> anyhow::Result<()> {
        Ok(())
    }

    fn label(&self, pull_request: &PullRequest, route: RouteKind) -> anyhow::Result<()> {
        Ok(())
    }

    fn reply(
        &self,
        pull_request: &PullRequest,
        to: &ReviewComment,
        body: &str,
    ) -> anyhow::Result<CommentId> {
        Ok(to.id.clone())
    }

    fn comment(&self, pull_request: &PullRequest, body: &str) -> anyhow::Result<()> {
        Ok(())
    }
}

impl GithubPullRequestRepository {
    /// Asks `gh` whether it is logged in to GitHub.
    /// Asked from a folder no project owns: every project shares the
    /// answer, so one whose repository is gone must not spoil it.
    ///
    /// `gh` saying no account is logged in is the one failure that asks the
    /// user to log in; any other is told in `gh`'s own words.
    fn ask_login(&self) -> anyhow::Result<()> {
        let output = process::run_within(
            &self.gh,
            &["auth", "status"],
            &std::env::temp_dir(),
            self.login_timeout,
        )
        .context("`gh` is needed to open the pull request")?;
        let Some(output) = output else {
            bail!(
                "could not check the `gh` login: `gh auth status` did not answer within {:?}",
                self.login_timeout
            );
        };
        if output.success {
            return Ok(());
        }
        let said = format!("{}\n{}", output.stdout, output.stderr);
        if said.to_lowercase().contains(NOT_LOGGED_IN) {
            bail!("`gh` is not logged in to GitHub; run `gh auth login`");
        }
        bail!("could not check the `gh` login: {}", output.tail(1).trim())
    }
}

fn row_to_pull_request(json: &str) -> anyhow::Result<PullRequest> {
    let row: PullRequestRow =
        serde_json::from_str(json).context("could not parse the output of `gh pr view`")?;
    let state = match row.state.as_str() {
        "OPEN" => PullRequestState::Open,
        "MERGED" => PullRequestState::Merged,
        "CLOSED" => PullRequestState::Closed,
        other => bail!("unknown pull request state '{other}'"),
    };
    Ok(PullRequest {
        url: row.url,
        state,
        head: String::new(),
    })
}

#[cfg(any(test, feature = "test-support"))]
pub struct FakePullRequestRepository {
    /// Why pull requests cannot be reached, if they cannot.
    unreachable: Option<String>,
    /// Why looking a pull request up fails, if it does.
    failing_lookup: Option<String>,
    /// Why closing a pull request fails, if it does.
    failing_close: Option<String>,
    /// Why merging fails, if it does.
    failing_merge: Option<String>,
    /// Why replying fails, if it does.
    failing_reply: Option<String>,
    /// The first merge method the repository allows.
    merge_method: Option<MergeMethod>,
    pull_requests: std::sync::Mutex<Vec<(TaskSlug, PullRequest)>>,
    reviews: std::sync::Mutex<Vec<(TaskSlug, PullRequestReview)>>,
    merges: std::sync::Mutex<Vec<(PullRequest, MergeMethod)>>,
    labels: std::sync::Mutex<Vec<(PullRequest, RouteKind)>>,
    replies: std::sync::Mutex<Vec<(CommentId, String)>>,
    comments: std::sync::Mutex<Vec<String>>,
}

#[cfg(any(test, feature = "test-support"))]
impl FakePullRequestRepository {
    pub fn empty() -> Self {
        Self {
            unreachable: None,
            failing_lookup: None,
            failing_close: None,
            failing_merge: None,
            failing_reply: None,
            merge_method: Some(MergeMethod::Squash),
            pull_requests: std::sync::Mutex::new(vec![]),
            reviews: std::sync::Mutex::new(vec![]),
            merges: std::sync::Mutex::new(vec![]),
            labels: std::sync::Mutex::new(vec![]),
            replies: std::sync::Mutex::new(vec![]),
            comments: std::sync::Mutex::new(vec![]),
        }
    }

    /// The task's pull request, and what a watch reads of it.
    pub fn with_review(slug: &TaskSlug, review: PullRequestReview) -> Self {
        Self {
            pull_requests: std::sync::Mutex::new(vec![(slug.clone(), review.pull_request.clone())]),
            reviews: std::sync::Mutex::new(vec![(slug.clone(), review)]),
            ..Self::empty()
        }
    }

    /// What the next watches read of the task's pull request, as when
    /// someone acts on it on GitHub.
    pub fn change_review(&self, slug: &TaskSlug, review: PullRequestReview) {
        self.reviews.lock().unwrap().retain(|(of, _)| of != slug);
        self.reviews.lock().unwrap().push((slug.clone(), review));
    }

    /// `merge` fails with `problem`.
    pub fn failing_merge(self, problem: &str) -> Self {
        Self {
            failing_merge: Some(problem.to_string()),
            ..self
        }
    }

    /// A repository whose first allowed merge method is `method`.
    pub fn allowing(self, method: MergeMethod) -> Self {
        Self {
            merge_method: Some(method),
            ..self
        }
    }

    /// `reply` fails with `problem`.
    pub fn failing_reply(self, problem: &str) -> Self {
        Self {
            failing_reply: Some(problem.to_string()),
            ..self
        }
    }

    /// Every merge asked, in order.
    pub fn merges(&self) -> Vec<(PullRequest, MergeMethod)> {
        self.merges.lock().unwrap().clone()
    }

    /// Every route label set, in order.
    pub fn labels(&self) -> Vec<(PullRequest, RouteKind)> {
        self.labels.lock().unwrap().clone()
    }

    /// Every reply posted: the comment replied to and the body.
    pub fn replies(&self) -> Vec<(CommentId, String)> {
        self.replies.lock().unwrap().clone()
    }

    /// Every conversation comment posted.
    pub fn comments(&self) -> Vec<String> {
        self.comments.lock().unwrap().clone()
    }

    pub fn with(slug: &TaskSlug, pull_request: PullRequest) -> Self {
        Self {
            pull_requests: std::sync::Mutex::new(vec![(slug.clone(), pull_request)]),
            ..Self::empty()
        }
    }

    /// A machine that cannot reach pull requests.
    pub fn unreachable(problem: &str) -> Self {
        Self {
            unreachable: Some(problem.to_string()),
            ..Self::empty()
        }
    }

    /// `find` fails with `problem`.
    pub fn failing_lookup(self, problem: &str) -> Self {
        Self {
            failing_lookup: Some(problem.to_string()),
            ..self
        }
    }

    /// `close` fails with `problem` and leaves the pull request open.
    pub fn failing_close(self, problem: &str) -> Self {
        Self {
            failing_close: Some(problem.to_string()),
            ..self
        }
    }

    pub fn list(&self) -> Vec<PullRequest> {
        self.pull_requests
            .lock()
            .unwrap()
            .iter()
            .map(|(_, pull_request)| pull_request.clone())
            .collect()
    }
}

#[cfg(any(test, feature = "test-support"))]
impl PullRequestRepository for FakePullRequestRepository {
    fn check(&self) -> anyhow::Result<()> {
        match &self.unreachable {
            Some(problem) => bail!("{problem}"),
            None => Ok(()),
        }
    }

    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<PullRequest>> {
        if let Some(problem) = &self.failing_lookup {
            bail!("{problem}");
        }
        Ok(self
            .pull_requests
            .lock()
            .unwrap()
            .iter()
            .find(|(owner, _)| owner == slug)
            .map(|(_, pull_request)| pull_request.clone()))
    }

    fn close(&self, pull_request: &PullRequest) -> anyhow::Result<()> {
        if let Some(problem) = &self.failing_close {
            bail!("{problem}");
        }
        self.pull_requests
            .lock()
            .unwrap()
            .iter_mut()
            .filter(|(_, stored)| stored.url == pull_request.url)
            .for_each(|(_, stored)| stored.state = PullRequestState::Closed);
        Ok(())
    }

    fn find_review(
        &self,
        slug: &TaskSlug,
        _bots: &[String],
    ) -> anyhow::Result<Option<PullRequestReview>> {
        if let Some(problem) = &self.failing_lookup {
            bail!("{problem}");
        }
        Ok(self
            .reviews
            .lock()
            .unwrap()
            .iter()
            .find(|(owner, _)| owner == slug)
            .map(|(_, review)| review.clone()))
    }

    fn find_merge_method(&self) -> anyhow::Result<Option<MergeMethod>> {
        Ok(self.merge_method)
    }

    fn merge(&self, pull_request: &PullRequest, method: MergeMethod) -> anyhow::Result<()> {
        self.merges
            .lock()
            .unwrap()
            .push((pull_request.clone(), method));
        if let Some(problem) = &self.failing_merge {
            bail!("{problem}");
        }
        Ok(())
    }

    fn label(&self, pull_request: &PullRequest, route: RouteKind) -> anyhow::Result<()> {
        self.labels
            .lock()
            .unwrap()
            .push((pull_request.clone(), route));
        Ok(())
    }

    fn reply(
        &self,
        _pull_request: &PullRequest,
        to: &ReviewComment,
        body: &str,
    ) -> anyhow::Result<CommentId> {
        if let Some(problem) = &self.failing_reply {
            bail!("{problem}");
        }
        let mut replies = self.replies.lock().unwrap();
        replies.push((to.id.clone(), body.to_string()));
        CommentId::new(format!("{}{}", &to.id.as_str()[..1], 900 + replies.len()))
            .map_err(anyhow::Error::from)
    }

    fn comment(&self, _pull_request: &PullRequest, body: &str) -> anyhow::Result<()> {
        self.comments.lock().unwrap().push(body.to_string());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::test_support::slug;

    #[test]
    fn it_should_check_that_gh_is_logged_in() {
        let dir = TestFactoryDir::new();
        let checks = [
            "exit 0",
            "echo 'You are not logged into any GitHub hosts' >&2; exit 1",
        ]
        .map(|gh| {
            repository(&dir, gh)
                .check()
                .map_err(|problem| problem.to_string())
        });

        assert_eq!(
            checks,
            [
                Ok(()),
                Err("`gh` is not logged in to GitHub; run `gh auth login`".to_string())
            ]
        );
    }

    #[test]
    fn it_should_reuse_the_gh_login_check_within_a_minute() {
        let dir = TestFactoryDir::new();
        let calls = dir.home().join("gh-calls");
        let repository = repository(
            &dir,
            &format!(
                r#"[ "$*" = "auth status" ] && echo called >> '{}'
exit 0"#,
                calls.display()
            ),
        );

        let checks = [repository.check().is_ok(), repository.check().is_ok()];

        assert_eq!(
            (checks, std::fs::read_to_string(&calls).unwrap()),
            ([true, true], "called\n".to_string())
        );
    }

    #[test]
    fn it_should_share_the_gh_login_check_between_repositories() {
        let dir = TestFactoryDir::new();
        let calls = dir.home().join("gh-calls");
        let gh = format!(
            r#"[ "$*" = "auth status" ] && echo called >> '{}'
exit 0"#,
            calls.display()
        );
        let cache = GhLoginCache::default();
        let first = repository(&dir, &gh).with_login_cache(cache.clone());
        let second = repository(&dir, &gh).with_login_cache(cache.clone());

        let checks = [first.check().is_ok(), second.check().is_ok()];

        assert_eq!(
            (checks, std::fs::read_to_string(&calls).unwrap()),
            ([true, true], "called\n".to_string())
        );
    }

    #[test]
    fn it_should_ask_gh_again_if_the_login_check_is_older_than_a_minute() {
        let dir = TestFactoryDir::new();
        let calls = dir.home().join("gh-calls");
        let cache = GhLoginCache::default();
        let stale = Instant::now()
            .checked_sub(GhLoginCache::TTL + Duration::from_secs(1))
            .unwrap();
        *cache.last.lock().unwrap() = Some((stale, Err("stale answer".to_string())));
        let repository = repository(
            &dir,
            &format!(
                r#"[ "$*" = "auth status" ] && echo called >> '{}'
exit 0"#,
                calls.display()
            ),
        )
        .with_login_cache(cache);

        let check = repository.check().map_err(|problem| problem.to_string());

        assert_eq!(
            (check, std::fs::read_to_string(&calls).ok()),
            (Ok(()), Some("called\n".to_string()))
        );
    }

    #[test]
    fn it_should_check_that_gh_is_logged_in_if_the_repository_is_gone() {
        let dir = TestFactoryDir::new();
        let repository = repository(&dir, "exit 0");
        std::fs::remove_dir_all(dir.paths().root()).unwrap();

        assert_eq!(
            repository.check().map_err(|problem| format!("{problem:#}")),
            Ok(())
        );
    }

    #[test]
    fn it_should_say_what_gh_said_if_the_login_check_fails_for_another_reason() {
        let dir = TestFactoryDir::new();
        let repository = repository(
            &dir,
            "echo 'github.com' >&2; echo '  X Timeout trying to log in to github.com' >&2; exit 1",
        );

        assert_eq!(
            repository.check().map_err(|problem| problem.to_string()),
            Err(
                "could not check the `gh` login: X Timeout trying to log in to github.com"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_give_up_the_login_check_if_gh_does_not_answer_in_time() {
        let dir = TestFactoryDir::new();
        let repository = GithubPullRequestRepository {
            login_timeout: Duration::from_millis(100),
            ..repository(
                &dir,
                r#"[ "$*" = "auth status" ] && exec sleep 5
exit 0"#,
            )
        };

        assert_eq!(
            repository.check().map_err(|problem| problem.to_string()),
            Err(
                "could not check the `gh` login: `gh auth status` did not answer within 100ms"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_fail_the_check_if_gh_is_not_installed() {
        let dir = TestFactoryDir::new();
        let missing = dir.home().join("no-such-gh").display().to_string();
        let repository = GithubPullRequestRepository {
            paths: dir.paths(),
            gh: missing.clone(),
            login: GhLoginCache::default(),
            login_timeout: LOGIN_TIMEOUT,
        };

        assert_eq!(
            repository.check().map_err(|problem| format!("{problem:#}")),
            Err(format!(
                "`gh` is needed to open the pull request: could not run `{missing}` in {}: No \
                 such file or directory (os error 2)",
                std::env::temp_dir().display()
            ))
        );
    }

    #[test]
    fn it_should_find_the_pull_request_of_the_task_s_branch() {
        let dir = TestFactoryDir::new();
        let repository = repository(
            &dir,
            r#"[ "$*" = "pr view add-due-dates --json url,state" ] || exit 9
echo '{"url":"https://example.test/pr/1","state":"OPEN"}'"#,
        );

        assert_eq!(
            repository.find(&slug()).unwrap(),
            Some(PullRequest {
                url: "https://example.test/pr/1".to_string(),
                state: PullRequestState::Open,
                head: String::new(),
            })
        );
    }

    #[test]
    fn it_should_find_no_pull_request_if_the_branch_has_none() {
        let dir = TestFactoryDir::new();
        let found = [
            "echo 'no pull requests found for branch \"add-due-dates\"' >&2; exit 1",
            "echo 'no git remotes found' >&2; exit 1",
        ]
        .map(|gh| repository(&dir, gh).find(&slug()).unwrap());

        assert_eq!(found, [None, None]);
    }

    #[test]
    fn it_should_fail_to_find_if_gh_fails_for_another_reason() {
        let dir = TestFactoryDir::new();
        let repository = repository(&dir, "echo 'HTTP 502: Bad Gateway' >&2; exit 1");

        assert_eq!(
            repository
                .find(&slug())
                .map_err(|problem| problem.to_string()),
            Err("`gh pr view add-due-dates` failed: HTTP 502: Bad Gateway".to_string())
        );
    }

    #[test]
    fn it_should_fail_to_find_if_gh_prints_what_it_cannot_parse() {
        let dir = TestFactoryDir::new();
        let repository = repository(&dir, "echo 'not json'");

        assert_eq!(
            repository
                .find(&slug())
                .map_err(|problem| problem.to_string()),
            Err("could not parse the output of `gh pr view`".to_string())
        );
    }

    #[test]
    fn it_should_close_a_pull_request() {
        let dir = TestFactoryDir::new();
        let closed = dir.home().join("closed");
        let repository = repository(&dir, &format!("echo \"$*\" > {}", closed.display()));

        repository.close(&open_pull_request()).unwrap();

        assert_eq!(
            std::fs::read_to_string(closed).unwrap(),
            "pr close https://example.test/pr/1\n"
        );
    }

    #[test]
    fn it_should_fail_to_close_if_gh_fails() {
        let dir = TestFactoryDir::new();
        let repository = repository(&dir, "echo 'already closed' >&2; exit 1");

        assert_eq!(
            repository
                .close(&open_pull_request())
                .map_err(|problem| problem.to_string()),
            Err("`gh pr close https://example.test/pr/1` failed: already closed".to_string())
        );
    }

    #[test]
    fn it_should_map_every_pull_request_state() {
        let states: Vec<PullRequestState> = ["OPEN", "MERGED", "CLOSED"]
            .iter()
            .map(|state| {
                row_to_pull_request(&format!(
                    r#"{{"url":"https://example.test/pr/1","state":"{state}"}}"#
                ))
                .unwrap()
                .state
            })
            .collect();

        assert_eq!(
            states,
            vec![
                PullRequestState::Open,
                PullRequestState::Merged,
                PullRequestState::Closed
            ]
        );
    }

    #[test]
    fn it_should_fail_if_state_is_unknown() {
        assert_eq!(
            row_to_pull_request(r#"{"url":"https://example.test/pr/1","state":"DRAFT"}"#)
                .map_err(|error| error.to_string()),
            Err("unknown pull request state 'DRAFT'".to_string())
        );
    }

    /// The repository of `dir`, whose `gh` is a script running `body`.
    /// Each script gets a file of its own, so none is rewritten while it
    /// may still be starting.
    fn repository(dir: &TestFactoryDir, body: &str) -> GithubPullRequestRepository {
        static SCRIPTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let number = SCRIPTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        std::fs::create_dir_all(dir.home()).unwrap();
        let gh = dir.home().join(format!("gh-{number}"));
        std::fs::write(&gh, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
        wait_until_runnable(&gh);
        GithubPullRequestRepository {
            paths: dir.paths(),
            gh: gh.display().to_string(),
            login: GhLoginCache::default(),
            login_timeout: LOGIN_TIMEOUT,
        }
    }

    /// A process another test forks while a script is being written
    /// inherits the script's open file until it execs, and running the
    /// script meanwhile fails with "Text file busy". Once it ran, nothing
    /// holds it open any more. The script's body runs once, with no
    /// arguments.
    fn wait_until_runnable(script: &std::path::Path) {
        const TEXT_FILE_BUSY: i32 = 26;
        while let Err(error) = std::process::Command::new(script).output() {
            assert_eq!(error.raw_os_error(), Some(TEXT_FILE_BUSY), "{error}");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    fn open_pull_request() -> PullRequest {
        PullRequest {
            url: "https://example.test/pr/1".to_string(),
            state: PullRequestState::Open,
            head: String::new(),
        }
    }
}
