use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, bail};
use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::domain::pull_request::account::Account;
use crate::domain::pull_request::check_conclusion::CheckConclusion;
use crate::domain::pull_request::check_run::CheckRun;
use crate::domain::pull_request::check_status::CheckStatus;
use crate::domain::pull_request::merge_method::MergeMethod;
use crate::domain::pull_request::mergeability::Mergeability;
use crate::domain::pull_request::posted_comment::PostedComment;
use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_activity::PullRequestActivity;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::pull_request::submitted_review::SubmittedReview;
use crate::domain::pull_request::submitted_review_state::SubmittedReviewState;
use crate::domain::review_comment::comment_id::CommentId;
use crate::domain::review_comment::comment_kind::CommentKind;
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
    /// issues/comments, files.
    fn find_activity(&self, slug: &TaskSlug) -> anyhow::Result<Option<PullRequestActivity>>;
    /// Every merge method the repository allows, in `MergeMethod::PREFERRED` order.
    fn find_merge_methods(&self) -> anyhow::Result<Vec<MergeMethod>>;
    /// `gh pr merge <url> --<method> --match-head-commit <head>`.
    fn merge(&self, pull_request: &PullRequest, method: MergeMethod) -> anyhow::Result<()>;
    /// Creates the label if missing (`gh label create --force`), adds it,
    /// removes the other route label if the pull request has it.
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
#[serde(rename_all = "camelCase")]
struct PullRequestRow {
    url: String,
    state: String,
    #[serde(default)]
    head_ref_oid: String,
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
        match self.view(slug, "url,state,headRefOid")? {
            Some(json) => row_to_pull_request(&json).map(Some),
            None => Ok(None),
        }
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

    fn find_activity(&self, slug: &TaskSlug) -> anyhow::Result<Option<PullRequestActivity>> {
        let Some(json) = self.view(slug, REVIEW_FIELDS)? else {
            return Ok(None);
        };
        let view: ReviewRow = parse(&json, "gh pr view")?;
        let pull_request = row_to_pull_request(&json)?;
        let behind_base = self.behind_by(&view.base_ref_name, &pull_request.head)?;
        let pulls = format!("repos/{{owner}}/{{repo}}/pulls/{}", view.number);
        let reviews: Vec<ReviewSummaryRow> = self.api_list(&format!("{pulls}/reviews"))?;
        let inline: Vec<InlineCommentRow> = self.api_list(&format!("{pulls}/comments"))?;
        let conversation: Vec<ConversationCommentRow> = self.api_list(&format!(
            "repos/{{owner}}/{{repo}}/issues/{}/comments",
            view.number
        ))?;
        let files: Vec<PullFileRow> = self.api_list(&format!("{pulls}/files"))?;
        Ok(Some(PullRequestActivity {
            head_committed_at: head_committed_at(&view.commits),
            mergeability: mergeability_of(&view.mergeable),
            behind_base,
            files: files.into_iter().map(|file| file.filename).collect(),
            labels: view.labels.into_iter().map(|label| label.name).collect(),
            checks: view.status_check_rollup.iter().map(row_to_check).collect(),
            reviews: (reviews.iter())
                .map(row_to_review)
                .collect::<anyhow::Result<_>>()?,
            comments: rows_to_comments(&inline, &conversation)?,
            pull_request,
        }))
    }

    fn find_merge_methods(&self) -> anyhow::Result<Vec<MergeMethod>> {
        let args = [
            "repo",
            "view",
            "--json",
            "squashMergeAllowed,mergeCommitAllowed,rebaseMergeAllowed",
        ];
        let allowed: MergeMethodsRow = parse(&self.gh(&args)?, "gh repo view")?;
        Ok(MergeMethod::PREFERRED
            .into_iter()
            .filter(|method| match method {
                MergeMethod::Squash => allowed.squash_merge_allowed,
                MergeMethod::Merge => allowed.merge_commit_allowed,
                MergeMethod::Rebase => allowed.rebase_merge_allowed,
            })
            .collect())
    }

    fn merge(&self, pull_request: &PullRequest, method: MergeMethod) -> anyhow::Result<()> {
        let method = format!("--{}", method.as_str());
        let args = [
            "pr",
            "merge",
            &pull_request.url,
            &method,
            "--match-head-commit",
            &pull_request.head,
        ];
        self.gh(&args).map(|_| ())
    }

    fn label(&self, pull_request: &PullRequest, route: RouteKind) -> anyhow::Result<()> {
        self.gh(&["label", "create", route.label(), "--force"])?;
        let view = self.gh(&["pr", "view", &pull_request.url, "--json", "labels"])?;
        let labelled: LabelsRow = parse(&view, "gh pr view")?;
        let other = route.other().label();
        let mut args = vec![
            "pr",
            "edit",
            &pull_request.url,
            "--add-label",
            route.label(),
        ];
        // gh fails the whole edit when asked to remove a label the
        // repository does not have, so only remove one the PR carries.
        if labelled.labels.iter().any(|label| label.name == other) {
            args.extend(["--remove-label", other]);
        }
        self.gh(&args).map(|_| ())
    }

    fn reply(
        &self,
        pull_request: &PullRequest,
        to: &ReviewComment,
        body: &str,
    ) -> anyhow::Result<CommentId> {
        match to.id.kind() {
            CommentKind::Inline => {
                let path = format!(
                    "repos/{{owner}}/{{repo}}/pulls/{}/comments/{}/replies",
                    number_of(pull_request)?,
                    to.id.number()
                );
                let body = format!("body={body}");
                let posted: PostedRow = parse(
                    &self.gh(&["api", "--method", "POST", &path, "-f", &body])?,
                    "gh api replies",
                )?;
                Ok(CommentId::new(format!("r{}", posted.id))?)
            }
            CommentKind::Conversation | CommentKind::Review => {
                let quoted = format!("{}\n\n{body}", quote(&to.body));
                let url = self.gh(&["pr", "comment", &pull_request.url, "--body", &quoted])?;
                comment_id_of_url(&url)
            }
        }
    }

    fn comment(&self, pull_request: &PullRequest, body: &str) -> anyhow::Result<()> {
        self.gh(&["pr", "comment", &pull_request.url, "--body", body])
            .map(|_| ())
    }
}

/// What a watch reads with `gh pr view`.
const REVIEW_FIELDS: &str =
    "url,state,headRefOid,number,baseRefName,mergeable,labels,statusCheckRollup,commits";

/// What GitHub says a check that failed concludes.
const FAILED_CONCLUSIONS: [&str; 6] = [
    "FAILURE",
    "ERROR",
    "CANCELLED",
    "TIMED_OUT",
    "ACTION_REQUIRED",
    "STARTUP_FAILURE",
];

impl GithubPullRequestRepository {
    /// `gh pr view <slug> --json <fields>`, or None when the branch has no
    /// pull request.
    fn view(&self, slug: &TaskSlug, fields: &str) -> anyhow::Result<Option<String>> {
        let output = process::run(
            &self.gh,
            &["pr", "view", slug.as_str(), "--json", fields],
            self.paths.root(),
        )?;
        if output.success {
            return Ok(Some(output.stdout));
        }
        if NO_PULL_REQUEST
            .iter()
            .any(|reason| output.stderr.contains(reason))
        {
            return Ok(None);
        }
        bail!("`gh pr view {slug}` failed: {}", output.stderr.trim())
    }

    /// `gh api <path>`'s output.
    fn api(&self, path: &str) -> anyhow::Result<String> {
        self.gh(&["api", path])
    }

    /// Every item of the list at `gh api <path>`, across all its pages.
    fn api_list<T: serde::de::DeserializeOwned>(&self, path: &str) -> anyhow::Result<Vec<T>> {
        let path = format!("{path}?per_page=100");
        let output = self.gh(&["api", &path, "--paginate", "--jq", ".[]"])?;
        (output.lines())
            .filter(|line| !line.trim().is_empty())
            .map(|line| parse(line, &format!("gh api {path}")))
            .collect()
    }

    /// How many commits `head` is behind `base`.
    fn behind_by(&self, base: &str, head: &str) -> anyhow::Result<u32> {
        let compare: CompareRow = parse(
            &self.api(&format!("repos/{{owner}}/{{repo}}/compare/{base}...{head}"))?,
            "gh api compare",
        )?;
        Ok(compare.behind_by)
    }

    /// Runs `gh` in the repository; its output, or a failure naming the
    /// command and what `gh` said.
    fn gh(&self, args: &[&str]) -> anyhow::Result<String> {
        let output = process::run(&self.gh, args, self.paths.root())?;
        if !output.success {
            bail!("`gh {}` failed: {}", shown_args(args), output.stderr.trim());
        }
        Ok(output.stdout)
    }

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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReviewRow {
    number: u64,
    base_ref_name: String,
    mergeable: String,
    #[serde(default)]
    labels: Vec<LabelRow>,
    #[serde(default)]
    status_check_rollup: Vec<CheckRow>,
    #[serde(default)]
    commits: Vec<CommitRow>,
}

/// A file of `gh api …/pulls/<n>/files`.
#[derive(Deserialize)]
struct PullFileRow {
    filename: String,
}

#[derive(Deserialize)]
struct LabelRow {
    name: String,
}

/// The labels of a pull request (`gh pr view --json labels`).
#[derive(Deserialize)]
struct LabelsRow {
    #[serde(default)]
    labels: Vec<LabelRow>,
}

/// A check run (`name`, `status`, `conclusion`) or a commit status
/// (`context`, `state`).
#[derive(Deserialize)]
struct CheckRow {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    context: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    conclusion: Option<String>,
    #[serde(default)]
    state: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CommitRow {
    committed_date: DateTime<Utc>,
}

#[derive(Deserialize)]
struct CompareRow {
    behind_by: u32,
}

#[derive(Deserialize)]
struct UserRow {
    login: String,
    #[serde(rename = "type", default)]
    kind: String,
}

impl UserRow {
    /// The account this user is, a bot when GitHub's type says so.
    fn account(&self) -> Account {
        Account {
            login: self.login.clone(),
            bot: self.kind == "Bot",
        }
    }
}

#[derive(Deserialize)]
struct ReviewSummaryRow {
    id: u64,
    user: UserRow,
    #[serde(default)]
    body: String,
    state: String,
    /// None while the review is pending, or once its commit is gone.
    #[serde(default)]
    commit_id: Option<String>,
    /// None while the review is pending, not submitted yet.
    #[serde(default)]
    submitted_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
struct InlineCommentRow {
    id: u64,
    user: UserRow,
    path: String,
    #[serde(default)]
    line: Option<u32>,
    #[serde(default)]
    original_line: Option<u32>,
    body: String,
    created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
struct ConversationCommentRow {
    id: u64,
    user: UserRow,
    body: String,
    created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MergeMethodsRow {
    squash_merge_allowed: bool,
    merge_commit_allowed: bool,
    rebase_merge_allowed: bool,
}

#[derive(Deserialize)]
struct PostedRow {
    id: u64,
}

fn parse<T: serde::de::DeserializeOwned>(json: &str, command: &str) -> anyhow::Result<T> {
    serde_json::from_str(json).with_context(|| format!("could not parse the output of `{command}`"))
}

/// A review as GitHub reports it, its id as its summary's comment id.
fn row_to_review(row: &ReviewSummaryRow) -> anyhow::Result<SubmittedReview> {
    Ok(SubmittedReview {
        id: CommentId::new(format!("v{}", row.id))?,
        author: row.user.account(),
        state: match row.state.as_str() {
            "APPROVED" => SubmittedReviewState::Approved,
            "CHANGES_REQUESTED" => SubmittedReviewState::ChangesRequested,
            "COMMENTED" => SubmittedReviewState::Commented,
            _ => SubmittedReviewState::Other,
        },
        body: row.body.clone(),
        commit: row.commit_id.clone(),
        submitted_at: row.submitted_at,
    })
}

/// The inline comments, then the conversation ones, as GitHub lists them.
fn rows_to_comments(
    inline: &[InlineCommentRow],
    conversation: &[ConversationCommentRow],
) -> anyhow::Result<Vec<PostedComment>> {
    let inline = inline.iter().map(|comment| {
        Ok(PostedComment {
            id: CommentId::new(format!("r{}", comment.id))?,
            author: comment.user.account(),
            path: Some(comment.path.clone()),
            line: comment.line.or(comment.original_line),
            body: comment.body.clone(),
            created_at: comment.created_at,
        })
    });
    let conversation = conversation.iter().map(|comment| {
        Ok(PostedComment {
            id: CommentId::new(format!("c{}", comment.id))?,
            author: comment.user.account(),
            path: None,
            line: None,
            body: comment.body.clone(),
            created_at: comment.created_at,
        })
    });
    inline.chain(conversation).collect()
}

/// When the last commit of the pull request was made.
fn head_committed_at(commits: &[CommitRow]) -> DateTime<Utc> {
    (commits.last())
        .map(|commit| commit.committed_date)
        .unwrap_or_default()
}

fn mergeability_of(mergeable: &str) -> Mergeability {
    match mergeable {
        "MERGEABLE" => Mergeability::Mergeable,
        "CONFLICTING" => Mergeability::Conflicting,
        _ => Mergeability::Unknown,
    }
}

/// A check run (`name`, `status`, `conclusion`) or a commit status
/// (`context`, `state`) in the factory's words: its name, or its context
/// when it has none; whether it runs; what it concluded.
fn row_to_check(row: &CheckRow) -> CheckRun {
    CheckRun {
        name: (row.name.as_deref())
            .filter(|name| !name.is_empty())
            .or(row.context.as_deref())
            .unwrap_or_default()
            .to_string(),
        status: status_of(row),
        conclusion: conclusion_of(row),
    }
}

/// A check run's `status`, else a commit status's `state`: pending while
/// `PENDING` or `EXPECTED`, completed once it says anything else.
fn status_of(row: &CheckRow) -> Option<CheckStatus> {
    match (row.status.as_deref(), row.state.as_deref()) {
        (Some("COMPLETED"), _) => Some(CheckStatus::Completed),
        (Some(_), _) => Some(CheckStatus::Pending),
        (None, Some("PENDING" | "EXPECTED")) => Some(CheckStatus::Pending),
        (None, Some(_)) => Some(CheckStatus::Completed),
        (None, None) => None,
    }
}

/// A check run's `conclusion`, else a commit status's `state`; none while
/// pending or empty.
fn conclusion_of(row: &CheckRow) -> Option<CheckConclusion> {
    match row.conclusion.as_deref().or(row.state.as_deref())? {
        "" | "PENDING" | "EXPECTED" => None,
        "SUCCESS" => Some(CheckConclusion::Success),
        "SKIPPED" => Some(CheckConclusion::Skipped),
        "NEUTRAL" => Some(CheckConclusion::Neutral),
        said if FAILED_CONCLUSIONS.contains(&said) => Some(CheckConclusion::Failure),
        _ => Some(CheckConclusion::Unknown),
    }
}

/// The number of a pull request, from its URL.
fn number_of(pull_request: &PullRequest) -> anyhow::Result<u64> {
    (pull_request.url.rsplit('/').next())
        .and_then(|number| number.parse().ok())
        .with_context(|| format!("no pull request number in '{}'", pull_request.url))
}

/// The id of the conversation comment at `url`, as `gh pr comment`
/// prints it: `…#issuecomment-<n>`.
fn comment_id_of_url(url: &str) -> anyhow::Result<CommentId> {
    let number = (url.trim().rsplit_once("#issuecomment-"))
        .map(|(_, number)| number)
        .with_context(|| format!("`gh pr comment` printed no comment URL: '{}'", url.trim()))?;
    Ok(CommentId::new(format!("c{number}"))?)
}

/// Every line of `body` quoted, as a reply quotes what it answers.
fn quote(body: &str) -> String {
    body.lines()
        .map(|line| format!("> {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The arguments of a `gh` command, as a failure names it: a body is long,
/// and only the command matters.
fn shown_args(args: &[&str]) -> String {
    let hides_next = |arg: &str| arg == "--body" || arg == "-f";
    args.iter()
        .scan(false, |skip, arg| {
            let hidden = *skip || hides_next(arg);
            *skip = !*skip && hides_next(arg);
            Some((!hidden).then_some(*arg))
        })
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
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
        head: row.head_ref_oid,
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
    activities: std::sync::Mutex<Vec<(TaskSlug, PullRequestActivity)>>,
    merges: std::sync::Mutex<Vec<(PullRequest, MergeMethod)>>,
    labels: std::sync::Mutex<Vec<(PullRequest, RouteKind)>>,
    replies: std::sync::Mutex<Vec<(CommentId, String)>>,
    comments: std::sync::Mutex<Vec<String>>,
    /// What every read after the first of a task's activity finds instead.
    later_activities: std::sync::Mutex<Vec<(TaskSlug, PullRequestActivity)>>,
    activity_reads: std::sync::atomic::AtomicUsize,
}

#[cfg(any(test, feature = "test-support"))]
impl FakePullRequestRepository {
    pub fn empty() -> Self {
        Self {
            later_activities: std::sync::Mutex::new(vec![]),
            activity_reads: std::sync::atomic::AtomicUsize::new(0),
            unreachable: None,
            failing_lookup: None,
            failing_close: None,
            failing_merge: None,
            failing_reply: None,
            merge_method: Some(MergeMethod::Squash),
            pull_requests: std::sync::Mutex::new(vec![]),
            activities: std::sync::Mutex::new(vec![]),
            merges: std::sync::Mutex::new(vec![]),
            labels: std::sync::Mutex::new(vec![]),
            replies: std::sync::Mutex::new(vec![]),
            comments: std::sync::Mutex::new(vec![]),
        }
    }

    /// The task's pull request, and what GitHub says about it.
    pub fn with_activity(slug: &TaskSlug, activity: PullRequestActivity) -> Self {
        Self {
            pull_requests: std::sync::Mutex::new(vec![(
                slug.clone(),
                activity.pull_request.clone(),
            )]),
            activities: std::sync::Mutex::new(vec![(slug.clone(), activity)]),
            ..Self::empty()
        }
    }

    /// What the next watches read of the task's pull request, as when
    /// someone acts on it on GitHub.
    pub fn change_activity(&self, slug: &TaskSlug, activity: PullRequestActivity) {
        self.activities.lock().unwrap().retain(|(of, _)| of != slug);
        self.activities
            .lock()
            .unwrap()
            .push((slug.clone(), activity));
    }

    /// Every read of the task's activity after the first finds `activity`,
    /// as when someone pushes while a watch is at work.
    pub fn changing_after_the_first_read(
        self,
        slug: &TaskSlug,
        activity: PullRequestActivity,
    ) -> Self {
        Self {
            later_activities: std::sync::Mutex::new(vec![(slug.clone(), activity)]),
            ..self
        }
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

    fn find_activity(&self, slug: &TaskSlug) -> anyhow::Result<Option<PullRequestActivity>> {
        if let Some(problem) = &self.failing_lookup {
            bail!("{problem}");
        }
        let read = self
            .activity_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let later = self.later_activities.lock().unwrap();
        if let Some((_, activity)) = later.iter().find(|(owner, _)| owner == slug)
            && read > 0
        {
            return Ok(Some(activity.clone()));
        }
        Ok(self
            .activities
            .lock()
            .unwrap()
            .iter()
            .find(|(owner, _)| owner == slug)
            .map(|(_, activity)| activity.clone()))
    }

    fn find_merge_methods(&self) -> anyhow::Result<Vec<MergeMethod>> {
        Ok(self.merge_method.into_iter().collect())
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
    use crate::domain::review_comment::comment_author::CommentAuthor;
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
    fn it_should_find_the_head_of_the_pull_request() {
        let dir = TestFactoryDir::new();
        let repository = repository(
            &dir,
            r#"[ "$*" = "pr view add-due-dates --json url,state,headRefOid" ] || exit 9
echo '{"url":"https://example.test/pr/1","state":"OPEN","headRefOid":"3f2a1c0d"}'"#,
        );

        assert_eq!(
            repository.find(&slug()).unwrap(),
            Some(PullRequest {
                url: "https://example.test/pr/1".to_string(),
                state: PullRequestState::Open,
                head: "3f2a1c0d".to_string(),
            })
        );
    }

    #[test]
    fn it_should_read_the_activity_of_a_pull_request() {
        let dir = TestFactoryDir::new();
        let repository = repository(&dir, REVIEWED);

        let activity = repository.find_activity(&slug());

        assert_eq!(
            activity.map_err(|problem| problem.to_string()),
            Ok(Some(PullRequestActivity {
                pull_request: PullRequest {
                    url: "https://example.test/pr/1".to_string(),
                    state: PullRequestState::Open,
                    head: "3f2a1c0d".to_string(),
                },
                head_committed_at: at("2026-12-01T10:00:00Z"),
                mergeability: Mergeability::Mergeable,
                behind_base: 2,
                files: vec!["src/todo.rs".to_string()],
                labels: vec!["route:auto".to_string()],
                checks: vec![CheckRun {
                    name: "test".to_string(),
                    status: Some(CheckStatus::Completed),
                    conclusion: Some(CheckConclusion::Success),
                }],
                reviews: vec![
                    SubmittedReview {
                        id: CommentId::new("v30").unwrap(),
                        author: user("alice"),
                        state: SubmittedReviewState::Approved,
                        body: String::new(),
                        commit: Some("3f2a1c0d".to_string()),
                        submitted_at: Some(at("2026-12-01T12:00:00Z")),
                    },
                    SubmittedReview {
                        id: CommentId::new("v31").unwrap(),
                        author: user("alice"),
                        state: SubmittedReviewState::ChangesRequested,
                        body: "split this up".to_string(),
                        commit: Some("1a".to_string()),
                        submitted_at: Some(at("2026-12-01T11:00:00Z")),
                    },
                    SubmittedReview {
                        id: CommentId::new("v32").unwrap(),
                        author: user("bob"),
                        state: SubmittedReviewState::Commented,
                        body: String::new(),
                        commit: Some("3f2a1c0d".to_string()),
                        submitted_at: Some(at("2026-12-01T11:10:00Z")),
                    },
                ],
                comments: vec![
                    PostedComment {
                        id: CommentId::new("r12").unwrap(),
                        author: user("alice"),
                        path: Some("src/todo.rs".to_string()),
                        line: Some(42),
                        body: "rename this".to_string(),
                        created_at: at("2026-12-01T11:30:00Z"),
                    },
                    PostedComment {
                        id: CommentId::new("c7").unwrap(),
                        author: user("coderabbit"),
                        path: None,
                        line: None,
                        body: "LGTM".to_string(),
                        created_at: at("2026-12-01T11:45:00Z"),
                    },
                ],
            }))
        );
    }

    #[test]
    fn it_should_read_each_check_as_github_reports_it() {
        let rows = serde_json::from_str::<Vec<CheckRow>>(
            r#"[{"name":"lint","status":"COMPLETED","conclusion":"SUCCESS"},
                {"name":"test","status":"COMPLETED","conclusion":"FAILURE"},
                {"name":"e2e","status":"IN_PROGRESS","conclusion":""},
                {"name":"build","status":"QUEUED"},
                {"name":"docs","status":"COMPLETED","conclusion":"SKIPPED"},
                {"name":"fmt","status":"COMPLETED","conclusion":"NEUTRAL"},
                {"name":"old","status":"COMPLETED","conclusion":"STALE"},
                {"name":"slow","status":"COMPLETED","conclusion":"TIMED_OUT"},
                {"name":"","context":"ci/unnamed","status":"COMPLETED","conclusion":"CANCELLED"},
                {"name":"silent"},
                {"context":"ci/legacy","state":"SUCCESS"},
                {"context":"ci/slow","state":"PENDING"},
                {"context":"ci/later","state":"EXPECTED"},
                {"context":"deploy","state":"ERROR"}]"#,
        )
        .unwrap();

        let checks: Vec<CheckRun> = rows.iter().map(row_to_check).collect();

        let check = |name: &str, status: Option<CheckStatus>, conclusion| CheckRun {
            name: name.to_string(),
            status,
            conclusion,
        };
        let completed = Some(CheckStatus::Completed);
        let pending = Some(CheckStatus::Pending);
        assert_eq!(
            checks,
            vec![
                check("lint", completed, Some(CheckConclusion::Success)),
                check("test", completed, Some(CheckConclusion::Failure)),
                check("e2e", pending, None),
                check("build", pending, None),
                check("docs", completed, Some(CheckConclusion::Skipped)),
                check("fmt", completed, Some(CheckConclusion::Neutral)),
                check("old", completed, Some(CheckConclusion::Unknown)),
                check("slow", completed, Some(CheckConclusion::Failure)),
                check("ci/unnamed", completed, Some(CheckConclusion::Failure)),
                check("silent", None, None),
                check("ci/legacy", completed, Some(CheckConclusion::Success)),
                check("ci/slow", pending, None),
                check("ci/later", pending, None),
                check("deploy", completed, Some(CheckConclusion::Failure)),
            ]
        );
    }

    #[test]
    fn it_should_read_a_conflicting_pull_request_with_every_review() {
        let dir = TestFactoryDir::new();
        let repository = repository(&dir, CONFLICTING);

        let activity = repository.find_activity(&slug());

        assert_eq!(
            activity.map_err(|problem| problem.to_string()),
            Ok(Some(PullRequestActivity {
                pull_request: PullRequest {
                    url: "https://example.test/pr/7".to_string(),
                    state: PullRequestState::Open,
                    head: "3f2a1c0d".to_string(),
                },
                head_committed_at: at("2026-12-01T10:00:00Z"),
                mergeability: Mergeability::Conflicting,
                behind_base: 0,
                files: vec![],
                labels: vec![],
                checks: vec![],
                reviews: vec![
                    SubmittedReview {
                        id: CommentId::new("v40").unwrap(),
                        author: user("bob"),
                        state: SubmittedReviewState::Commented,
                        body: "nit: naming".to_string(),
                        commit: Some("3f2a1c0d".to_string()),
                        submitted_at: Some(at("2026-12-01T11:00:00Z")),
                    },
                    SubmittedReview {
                        id: CommentId::new("v41").unwrap(),
                        author: user("alice"),
                        state: SubmittedReviewState::ChangesRequested,
                        body: String::new(),
                        commit: Some("3f2a1c0d".to_string()),
                        submitted_at: Some(at("2026-12-01T12:00:00Z")),
                    },
                ],
                comments: vec![],
            }))
        );
    }

    #[test]
    fn it_should_read_every_review_state_a_pending_review_included() {
        let dir = TestFactoryDir::new();
        let repository = repository(&dir, DECIDED);

        let activity = repository
            .find_activity(&slug())
            .unwrap()
            .expect("an activity");

        let reviews: Vec<_> = (activity.reviews.iter())
            .map(|review| (review.id.to_string(), review.state, review.submitted_at))
            .collect();
        let submitted = |time: &str| Some(at(time));
        assert_eq!(
            reviews,
            vec![
                (
                    "v51".to_string(),
                    SubmittedReviewState::Approved,
                    submitted("2026-12-01T11:00:00Z")
                ),
                (
                    "v52".to_string(),
                    SubmittedReviewState::ChangesRequested,
                    submitted("2026-12-01T12:00:00Z")
                ),
                (
                    "v53".to_string(),
                    SubmittedReviewState::Commented,
                    submitted("2026-12-01T12:10:00Z")
                ),
                (
                    "v54".to_string(),
                    SubmittedReviewState::Commented,
                    submitted("2026-12-01T12:20:00Z")
                ),
                (
                    "v55".to_string(),
                    SubmittedReviewState::Other,
                    submitted("2026-12-01T12:30:00Z")
                ),
                ("v56".to_string(), SubmittedReviewState::Other, None),
            ]
        );
    }

    #[test]
    fn it_should_reply_in_an_inline_thread_of_the_pull_request_s_own_number() {
        let dir = TestFactoryDir::new();
        let calls = dir.home().join("calls");
        let repository = repository(&dir, &recording(&calls, r#"echo '{"id":13}'"#));
        let seventh = PullRequest {
            url: "https://example.test/pr/7".to_string(),
            ..headed()
        };

        let reply = repository.reply(&seventh, &commented("r12", "rename this"), "Renamed.");

        assert_eq!(
            (
                reply.map_err(|problem| problem.to_string()),
                std::fs::read_to_string(calls).unwrap()
            ),
            (
                Ok(CommentId::new("r13").unwrap()),
                "api --method POST repos/{owner}/{repo}/pulls/7/comments/12/replies -f \
                 body=Renamed.\n"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_read_an_account_as_a_bot_only_if_github_types_it_so() {
        let row = |login: &str, kind: &str| UserRow {
            login: login.to_string(),
            kind: kind.to_string(),
        };

        let read =
            [row("renovate", "Bot"), row("dependabot[bot]", "User")].map(|row| row.account());

        assert_eq!(
            read,
            [
                Account {
                    login: "renovate".to_string(),
                    bot: true,
                },
                user("dependabot[bot]"),
            ]
        );
    }

    #[test]
    fn it_should_merge_pinned_to_the_head_commit() {
        let dir = TestFactoryDir::new();
        let calls = dir.home().join("calls");
        let repository = repository(&dir, &recording(&calls, ""));

        let merged = repository.merge(&headed(), MergeMethod::Squash);

        assert_eq!(
            (merged.is_ok(), std::fs::read_to_string(calls).unwrap()),
            (
                true,
                "pr merge https://example.test/pr/1 --squash --match-head-commit 3f2a1c0d\n"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_find_every_merge_method_the_repository_allows() {
        let dir = TestFactoryDir::new();
        let allowing = |squash: bool, merge: bool| {
            repository(
                &dir,
                &format!(
                    r#"[ "$*" = "repo view --json squashMergeAllowed,mergeCommitAllowed,rebaseMergeAllowed" ] || exit 9
echo '{{"squashMergeAllowed":{squash},"mergeCommitAllowed":{merge},"rebaseMergeAllowed":true}}'"#
                ),
            )
            .find_merge_methods()
            .unwrap()
        };

        assert_eq!(
            [
                allowing(true, true),
                allowing(false, true),
                allowing(false, false)
            ],
            [
                vec![MergeMethod::Squash, MergeMethod::Merge, MergeMethod::Rebase],
                vec![MergeMethod::Merge, MergeMethod::Rebase],
                vec![MergeMethod::Rebase]
            ]
        );
    }

    #[test]
    fn it_should_create_the_route_label_and_swap_it() {
        let dir = TestFactoryDir::new();
        let calls = dir.home().join("calls");
        let labelled = r#"case "$1 $2" in
"pr view") echo '{"labels":[{"id":"L1","name":"route:auto","color":"ededed"}]}' ;;
esac"#;
        let repository = repository(&dir, &recording(&calls, labelled));

        repository.label(&headed(), RouteKind::Human).unwrap();

        assert_eq!(
            std::fs::read_to_string(calls).unwrap(),
            "label create route:human --force\n\
             pr view https://example.test/pr/1 --json labels\n\
             pr edit https://example.test/pr/1 --add-label route:human --remove-label route:auto\n"
        );
    }

    #[test]
    fn it_should_only_add_the_route_label_if_the_pull_request_has_no_route_label() {
        let dir = TestFactoryDir::new();
        let calls = dir.home().join("calls");
        let unlabelled = r#"case "$1 $2" in
"pr view") echo '{"labels":[]}' ;;
esac"#;
        let repository = repository(&dir, &recording(&calls, unlabelled));

        repository.label(&headed(), RouteKind::Human).unwrap();

        assert_eq!(
            std::fs::read_to_string(calls).unwrap(),
            "label create route:human --force\n\
             pr view https://example.test/pr/1 --json labels\n\
             pr edit https://example.test/pr/1 --add-label route:human\n"
        );
    }

    #[test]
    fn it_should_reply_in_an_inline_thread_and_return_its_id() {
        let dir = TestFactoryDir::new();
        let calls = dir.home().join("calls");
        let repository = repository(&dir, &recording(&calls, r#"echo '{"id":13}'"#));

        let reply = repository.reply(&headed(), &commented("r12", "rename this"), "Renamed.");

        assert_eq!(
            (
                reply.map_err(|problem| problem.to_string()),
                std::fs::read_to_string(calls).unwrap()
            ),
            (
                Ok(CommentId::new("r13").unwrap()),
                "api --method POST repos/{owner}/{repo}/pulls/1/comments/12/replies -f \
                 body=Renamed.\n"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_reply_to_a_conversation_comment_quoting_it() {
        let dir = TestFactoryDir::new();
        let calls = dir.home().join("calls");
        let repository = repository(
            &dir,
            &recording(&calls, "echo 'https://example.test/pr/1#issuecomment-8'"),
        );

        let reply = repository.reply(
            &headed(),
            &commented("c7", "add a test\nfor overdue"),
            "Added.",
        );

        assert_eq!(
            (
                reply.map_err(|problem| problem.to_string()),
                std::fs::read_to_string(calls).unwrap()
            ),
            (
                Ok(CommentId::new("c8").unwrap()),
                "pr comment https://example.test/pr/1 --body > add a test\n> for overdue\n\nAdded.\n"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_post_a_comment() {
        let dir = TestFactoryDir::new();
        let calls = dir.home().join("calls");
        let repository = repository(&dir, &recording(&calls, ""));

        repository.comment(&headed(), "/approve").unwrap();

        assert_eq!(
            std::fs::read_to_string(calls).unwrap(),
            "pr comment https://example.test/pr/1 --body /approve\n"
        );
    }

    #[test]
    fn it_should_leave_the_text_posted_out_of_a_failed_gh_command() {
        let dir = TestFactoryDir::new();
        let repository = repository(&dir, "[ $# -eq 0 ] && exit 0\necho 'HTTP 422' >&2; exit 1");

        let failures = [
            repository.comment(&headed(), "/approve"),
            repository
                .reply(&headed(), &commented("r12", "rename this"), "Renamed.")
                .map(|_| ()),
        ]
        .map(|failed| failed.map_err(|problem| problem.to_string()));

        assert_eq!(
            failures,
            [
                Err("`gh pr comment https://example.test/pr/1` failed: HTTP 422".to_string()),
                Err(
                    "`gh api --method POST repos/{owner}/{repo}/pulls/1/comments/12/replies` \
                     failed: HTTP 422"
                        .to_string()
                ),
            ]
        );
    }

    #[test]
    fn it_should_fail_to_merge_if_gh_refuses() {
        let dir = TestFactoryDir::new();
        let repository = repository(
            &dir,
            "echo 'Head branch was modified. Review and try the merge again.' >&2; exit 1",
        );

        assert_eq!(
            repository
                .merge(&headed(), MergeMethod::Squash)
                .map_err(|problem| problem.to_string()),
            Err(
                "`gh pr merge https://example.test/pr/1 --squash --match-head-commit 3f2a1c0d` \
                 failed: Head branch was modified. Review and try the merge again."
                    .to_string()
            )
        );
    }

    /// A `gh` that answers every read of a watch from recorded JSON.
    const REVIEWED: &str = r#"case "$*" in
"pr view add-due-dates --json url,state,headRefOid,number,baseRefName,mergeable,labels,statusCheckRollup,commits")
  echo '{"url":"https://example.test/pr/1","state":"OPEN","headRefOid":"3f2a1c0d","number":1,"baseRefName":"main","mergeable":"MERGEABLE","labels":[{"id":"L1","name":"route:auto","color":"ededed"}],"statusCheckRollup":[{"__typename":"CheckRun","name":"test","status":"COMPLETED","conclusion":"SUCCESS"}],"commits":[{"oid":"1a","committedDate":"2026-11-30T10:00:00Z"},{"oid":"3f2a1c0d","committedDate":"2026-12-01T10:00:00Z"}]}' ;;
"api repos/{owner}/{repo}/compare/main...3f2a1c0d")
  echo '{"status":"diverged","ahead_by":1,"behind_by":2}' ;;
"api repos/{owner}/{repo}/pulls/1/reviews?per_page=100 --paginate --jq .[]")
  echo '{"id":30,"user":{"login":"alice","type":"User"},"body":"","state":"APPROVED","commit_id":"3f2a1c0d","submitted_at":"2026-12-01T12:00:00Z"}'
  echo '{"id":31,"user":{"login":"alice","type":"User"},"body":"split this up","state":"CHANGES_REQUESTED","commit_id":"1a","submitted_at":"2026-12-01T11:00:00Z"}'
  echo '{"id":32,"user":{"login":"bob","type":"User"},"body":"","state":"COMMENTED","commit_id":"3f2a1c0d","submitted_at":"2026-12-01T11:10:00Z"}' ;;
"api repos/{owner}/{repo}/pulls/1/comments?per_page=100 --paginate --jq .[]")
  echo '{"id":12,"user":{"login":"alice","type":"User"},"path":"src/todo.rs","line":42,"original_line":40,"body":"rename this","created_at":"2026-12-01T11:30:00Z"}' ;;
"api repos/{owner}/{repo}/issues/1/comments?per_page=100 --paginate --jq .[]")
  echo '{"id":7,"user":{"login":"coderabbit","type":"User"},"body":"LGTM","created_at":"2026-12-01T11:45:00Z"}' ;;
"api repos/{owner}/{repo}/pulls/1/files?per_page=100 --paginate --jq .[]")
  echo '{"filename":"src/todo.rs","additions":3}' ;;
*) echo "unexpected: $*" >&2; exit 9 ;;
esac"#;

    /// A `gh` that answers the reads of a watch of a conflicting pull
    /// request whose reviews are a comment and a bare request for changes.
    const CONFLICTING: &str = r#"case "$*" in
"pr view add-due-dates --json url,state,headRefOid,number,baseRefName,mergeable,labels,statusCheckRollup,commits")
  echo '{"url":"https://example.test/pr/7","state":"OPEN","headRefOid":"3f2a1c0d","number":7,"baseRefName":"main","mergeable":"CONFLICTING","commits":[{"oid":"3f2a1c0d","committedDate":"2026-12-01T10:00:00Z"}]}' ;;
"api repos/{owner}/{repo}/compare/main...3f2a1c0d")
  echo '{"status":"ahead","ahead_by":1,"behind_by":0}' ;;
"api repos/{owner}/{repo}/pulls/7/reviews?per_page=100 --paginate --jq .[]")
  echo '{"id":40,"user":{"login":"bob","type":"User"},"body":"nit: naming","state":"COMMENTED","commit_id":"3f2a1c0d","submitted_at":"2026-12-01T11:00:00Z"}'
  echo '{"id":41,"user":{"login":"alice","type":"User"},"body":"","state":"CHANGES_REQUESTED","commit_id":"3f2a1c0d","submitted_at":"2026-12-01T12:00:00Z"}' ;;
"api repos/{owner}/{repo}/pulls/7/comments?per_page=100 --paginate --jq .[]")
  true ;;
"api repos/{owner}/{repo}/issues/7/comments?per_page=100 --paginate --jq .[]")
  true ;;
"api repos/{owner}/{repo}/pulls/7/files?per_page=100 --paginate --jq .[]")
  true ;;
*) echo "unexpected: $*" >&2; exit 9 ;;
esac"#;

    /// A `gh` that answers the reads of a pull request whose reviews are
    /// an approval with a body, a change request, two comment reviews
    /// (one empty), a dismissed one and a pending one not submitted yet.
    const DECIDED: &str = r#"case "$*" in
"pr view add-due-dates --json url,state,headRefOid,number,baseRefName,mergeable,labels,statusCheckRollup,commits")
  echo '{"url":"https://example.test/pr/9","state":"OPEN","headRefOid":"3f2a1c0d","number":9,"baseRefName":"main","mergeable":"MERGEABLE","commits":[{"oid":"3f2a1c0d","committedDate":"2026-12-01T10:00:00Z"}]}' ;;
"api repos/{owner}/{repo}/compare/main...3f2a1c0d")
  echo '{"status":"ahead","ahead_by":1,"behind_by":0}' ;;
"api repos/{owner}/{repo}/pulls/9/reviews?per_page=100 --paginate --jq .[]")
  echo '{"id":51,"user":{"login":"alice","type":"User"},"body":"LGTM","state":"APPROVED","commit_id":"3f2a1c0d","submitted_at":"2026-12-01T11:00:00Z"}'
  echo '{"id":52,"user":{"login":"bob","type":"User"},"body":"split this up","state":"CHANGES_REQUESTED","commit_id":"3f2a1c0d","submitted_at":"2026-12-01T12:00:00Z"}'
  echo '{"id":53,"user":{"login":"carol","type":"User"},"body":"nit","state":"COMMENTED","commit_id":"3f2a1c0d","submitted_at":"2026-12-01T12:10:00Z"}'
  echo '{"id":54,"user":{"login":"carol","type":"User"},"body":"","state":"COMMENTED","commit_id":"3f2a1c0d","submitted_at":"2026-12-01T12:20:00Z"}'
  echo '{"id":55,"user":{"login":"dave","type":"User"},"body":"old","state":"DISMISSED","commit_id":"3f2a1c0d","submitted_at":"2026-12-01T12:30:00Z"}'
  echo '{"id":56,"user":{"login":"erin","type":"User"},"body":"draft","state":"PENDING","commit_id":null}' ;;
"api repos/{owner}/{repo}/pulls/9/comments?per_page=100 --paginate --jq .[]")
  true ;;
"api repos/{owner}/{repo}/issues/9/comments?per_page=100 --paginate --jq .[]")
  true ;;
"api repos/{owner}/{repo}/pulls/9/files?per_page=100 --paginate --jq .[]")
  true ;;
*) echo "unexpected: $*" >&2; exit 9 ;;
esac"#;

    /// A `gh` that writes each call's arguments to `calls`, then runs
    /// `then`. The run that checks the script can start has none.
    fn recording(calls: &std::path::Path, then: &str) -> String {
        format!(
            "[ $# -eq 0 ] && exit 0\necho \"$*\" >> '{}'\n{then}",
            calls.display()
        )
    }

    /// The task's open pull request at its head commit.
    fn headed() -> PullRequest {
        PullRequest {
            head: "3f2a1c0d".to_string(),
            ..open_pull_request()
        }
    }

    fn commented(id: &str, body: &str) -> ReviewComment {
        ReviewComment {
            id: CommentId::new(id).unwrap(),
            author: CommentAuthor {
                login: "alice".to_string(),
                bot: false,
            },
            path: None,
            line: None,
            body: body.to_string(),
            created_at: crate::test_support::now(),
            from_factory: false,
            round: None,
            outcome: None,
        }
    }

    fn at(time: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(time).unwrap().to_utc()
    }

    /// A person's account.
    fn user(login: &str) -> Account {
        Account {
            login: login.to_string(),
            bot: false,
        }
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
    #[expect(
        clippy::disallowed_methods,
        reason = "baseline: waits with a sleep of its own; move it to `eventually`, then drop this"
    )]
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
