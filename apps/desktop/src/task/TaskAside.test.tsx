import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type HistoryEntry, type Phase, type TaskDetail } from "../api/factory";
import type { FakeTask } from "../api/fake-task";
import { saveSettings } from "../api/settings";
import { aPaidSession } from "../test-support/archived-fake-task-builder";
import { READY, TEST_NOW, boardProject, startNewFake, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { aFakeTask } from "../test-support/fake-task-builder";
import { openTask, renderApp } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { activityItems } from "./activity";
import { TaskAside } from "./TaskAside";
import type { TaskDocument } from "./task-documents";

const DUE_DATES = "Set a due date on a todo and see what is overdue.";
const COMPLETIONS = "Generate shell completions for bash, zsh and fish.";
const ARCHIVE = "Move finished todos out of the main list into an archive file.";
const SORT = "sort-by-created-date";
const SORT_DESCRIPTION = "A --sort created option on the list command.";
const MIGRATIONS = "touches migrations/0003_due.sql (migrations/**)";

it("should head the side with the number and title", async () => {
  onABoardWith(aPlannedTask());
  theFake().setTitle("todo-cli", "add-due-dates", "Due dates");

  renderAside(await theFake().task("todo-cli", "add-due-dates"));

  const heading = within(aside()).getByRole("heading", { level: 1 });
  expect([heading.previousElementSibling?.textContent, heading.textContent]).toEqual(["#4", "Due dates"]);
});

it("should head an untitled task with its description", async () => {
  onABoardWith(aPlannedTask());

  renderAside(await theFake().task("todo-cli", "add-due-dates"));

  expect(within(aside()).getByRole("heading", { level: 1 }).textContent).toEqual(DUE_DATES.replace(/\.$/, "."));
});

it("should not show the slug or the branch", async () => {
  onABoardWith(aPlannedTask());
  const detail = await theFake().task("todo-cli", "add-due-dates");

  renderAside({ ...detail, task: { ...detail.task, branch: "feature/due-dates" } });

  expect(aside().textContent).not.toMatch(/add-due-dates|feature\/due-dates/);
});

it("should say a merged task merged and when", async () => {
  onABoardWith(aMergedTask());

  renderAside(await theFake().task("todo-cli", "pin-todos"));

  expect(within(aside()).getByText("✓ merged 7 Dec")).toHaveClass("tone-done");
});

it("should say a cancelled task was cancelled and when", async () => {
  onABoardWith(aCancelledTask());

  renderAside(await theFake().task("todo-cli", "drop-colours"));

  expect(within(aside()).getByText("✕ cancelled 6 Dec")).toHaveClass("tone-muted");
});

it("should not show the pull request card on a closed task", async () => {
  onABoardWith(aMergedTask());

  renderAside(await theFake().task("todo-cli", "pin-todos"));

  expect(screen.queryByRole("region", { name: /^Pull request/ })).toBeNull();
});

it("should say a task waits on you and for how long", async () => {
  onABoardWith(
    aFakeTask(
      { slug: "config-file-support", phase: "planning", blocked: "the planner has questions", updated_at: ago(12) },
      { history: [entry(days(1), "created", "backlog", "backlog"), entry(ago(12), "needs-human", "planning", "planning", "the planner has questions")] },
    ),
  );
  renderAside(await theFake().task("todo-cli", "config-file-support"));

  expect(within(aside()).getByText("● waiting on you · 12 m")).toHaveClass("tone-human");
});

it("should say an agent is running", async () => {
  onABoardWith(
    aFakeTask(
      { slug: "search-todos", phase: "planning", agent_running: true, agent_started_at: ago(5), updated_at: ago(5) },
      { history: [entry(days(1), "created", "backlog", "backlog"), entry(ago(5), "started", "backlog", "planning")] },
    ),
  );
  renderAside(await theFake().task("todo-cli", "search-todos"));

  expect(within(aside()).getByText("● agent running · 5 m")).toHaveClass("tone-running");
});

it("should say a backlog task is not started", async () => {
  onABoardWith(aBacklogTask());
  renderAside(await theFake().task("todo-cli", "archive-done-todos"));

  expect(within(aside()).getByText("not started · added yesterday")).toBeInTheDocument();
});

it("should show the pull request card", async () => {
  onABoardWith(aTaskWithAPullRequest(), aPlannedTask());
  const first = renderAside(await theFake().task("todo-cli", "tag-todos"));
  const card = screen.getByRole("region", { name: "Pull request #48" });
  const lines = ["Open", "✓ tests", "✕ ci green", "No review yet", "branch up to date", "Open on GitHub ↗"].map((text) => within(card).queryByText(text) !== null);
  first.unmount();

  renderAside(await theFake().task("todo-cli", "add-due-dates"));

  expect([lines, screen.queryByRole("region", { name: /^Pull request/ })]).toEqual([[true, true, true, true, true, true], null]);
});

it("should list the phases with their times", async () => {
  onABoardWith(aPlannedTask());
  renderAside(await theFake().task("todo-cli", "add-due-dates"));

  const phases = within(screen.getByRole("list", { name: "Phases" })).getAllByRole("listitem");

  expect([phases.map((phase) => phase.textContent), phases.map((phase) => phase.getAttribute("aria-current")), phases[3]?.className]).toEqual([
    [expect.stringMatching(/^Backlog1 d/), "Planning35 m", "Ready to build25 m", "Building", "Verification", "Publishing"],
    [null, null, "step", null, null, null],
    "phase-upcoming",
  ]);
});

it("should list an ended task's phases as done with the date it closed", async () => {
  onABoardWith(aMergedTask());

  renderAside(await theFake().task("todo-cli", "pin-todos"));

  const phases = within(screen.getByRole("list", { name: "Phases" })).getAllByRole("listitem");
  expect([phases.map((phase) => phase.getAttribute("aria-current")).filter(Boolean), phases[phases.length - 1]?.textContent, phases.map((phase) => phase.className)]).toEqual([
    [],
    "Closed7 Dec 16:30",
    phases.map(() => "phase-done"),
  ]);
});

it("should say an ended task's cost in total", async () => {
  onABoardWith(aMergedTask());

  renderAside(await theFake().task("todo-cli", "pin-todos"));

  expect(within(aside()).getByText("$11.45").parentElement?.textContent).toEqual("$11.45 total");
});

it("should show a phase move with both phase labels", async () => {
  onABoardWith(aPlannedTask());

  renderAside(await theFake().task("todo-cli", "add-due-dates"));

  const latest = within(activitySection()).getAllByRole("listitem")[0]!;
  expect(["Planning", "Ready to build"].map((label) => within(latest).queryByText(label, { selector: ".badge" }) !== null)).toEqual([true, true]);
});

it("should show the cost and open its detail", async () => {
  onABoardWith(aTaskWithAPullRequest());
  const shown: TaskDocument[] = [];
  renderAside(await theFake().task("todo-cli", "tag-todos"), (document) => shown.push(document));

  await userEvent.click(within(aside()).getByRole("button", { name: "Detail ▸" }));

  expect([within(aside()).getByText("$33.60") !== null, shown]).toEqual([true, ["usage"]]);
});

it("should list the latest four activity entries and open all", async () => {
  onABoardWith(aPlannedTask());
  const shown: TaskDocument[] = [];
  renderAside(await theFake().task("todo-cli", "add-due-dates"), (document) => shown.push(document));

  await userEvent.click(within(aside()).getByRole("button", { name: "All activity ▸" }));

  expect([activityLines(), shown]).toEqual([["Planning → Ready to build", "You answered: Q1.", "Stopped for you: the planner has questions.", "You started planning."], ["activity"]]);
});

it("should date an activity entry from another day", async () => {
  startNewFake({ projects: [aFakeProject([aPlannedTask()])], clock: fakeClock(new Date(2026, 11, 4, 12, 0)) });
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const yesterday = { at: new Date(2026, 11, 3, 14, 50).toISOString(), event: "approved", from: "ready-to-build" as const, to: "building" as const, note: undefined };
  const dated = { ...detail, history: [...detail.history.map((entry) => ({ ...entry, at: new Date(2026, 11, 3, 9, 0).toISOString() })), yesterday] };

  renderInApp(<TaskAside detail={dated} readiness={READY} activity={activityItems(dated)} onShowDocument={() => {}} />);

  expect(within(activitySection()).getAllByRole("listitem")[0]?.firstElementChild?.textContent).toEqual("3 Dec 14:50");
});

it("should offer cancel and the worktree on a task at work", async () => {
  onABoardWith(aTaskStoppedByLint());
  const user = await renderApp();
  await openTask(user, COMPLETIONS);
  const actions = screen.getByRole("region", { name: "Actions" });
  const offered = ["Open worktree in VS Code", "Cancel task", "Remove record"].map((name) => within(actions).queryByRole("button", { name }) !== null);

  await user.click(within(actions).getByRole("button", { name: "Cancel task" }));

  expect([offered, screen.getByRole("dialog", { name: "Cancel this task?" }) !== null]).toEqual([[true, true, false], true]);
});

it("should offer only delete on a backlog task", async () => {
  onABoardWith(aBacklogTask());
  const user = await renderApp();
  await openTask(user, ARCHIVE);
  const actions = screen.getByRole("region", { name: "Actions" });
  const offered = within(actions).getAllByRole("button").map((button) => button.textContent);

  await user.click(within(actions).getByRole("button", { name: "Delete task" }));

  expect(await screen.findByRole("button", { name: "New task" })).toBeInTheDocument();
  expect([offered, (await boardProject("todo-cli")).tasks.map((task) => task.slug).includes("archive-done-todos")]).toEqual([["Delete task"], false]);
});

it("should fail to delete if the factory refuses, and stay on the task", async () => {
  onABoardWith(aBacklogTask());
  theFake().refuse("remove", new Refusal("the task is locked by another command"));
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Delete task" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("the task is locked by another command");
  expect(screen.getByRole("heading", { name: "Activity" })).toBeInTheDocument();
});

it("should still offer remove record on a task closed today", async () => {
  onABoardWith(
    aFakeTask(
      { slug: "pin-todos", phase: "closed", pull_request_url: "https://github.com/sample/todo-cli/pull/41", updated_at: ago(20) },
      { history: [entry(ago(20), "closed", "review", "closed")], pull_request_merged: true },
    ),
  );
  const detail = await theFake().task("todo-cli", "pin-todos");

  renderInApp(<TaskAside detail={detail} readiness={READY} activity={[]} onShowDocument={() => {}} />);

  expect(within(aside()).getByRole("button", { name: "Remove record" })).toBeInTheDocument();
});

it("should show an archived task without any move", async () => {
  onABoardWith(aFakeTask({ slug: "add-done-command", phase: "closed", updated_at: days(3) }, { history: [entry(days(3), "closed", "review", "closed")] }));
  const detail = await theFake().task("todo-cli", "add-done-command");
  const human = { kind: "human" as const, reasons: ["touches migrations"], set_by_person: false };
  const archived = { ...detail, task: { ...detail.task, archived: true, route: human, pull_request_url: "https://github.com/sample/todo-cli/pull/9" } };

  renderInApp(<TaskAside detail={archived} readiness={READY} activity={[]} onShowDocument={() => {}} />);

  expect(within(screen.getByRole("region", { name: "Actions" })).queryAllByRole("button")).toEqual([]);
  expect(within(route()).getByText("Needs a person")).toBeInTheDocument();
});

it("should show a task in a phase and on a route the app does not know without any move", async () => {
  onABoardWith(aFakeTask({ slug: "triaged", phase: "unknown", worktree: undefined, route: { kind: "unknown", reasons: ["a newer server's"], set_by_person: false } }));

  renderAside(await theFake().task("todo-cli", "triaged"));

  expect([
    within(aside()).getByText("Unknown", { selector: ".badge" }) !== null,
    routeLines(),
    within(screen.getByRole("region", { name: "Actions" })).queryAllByRole("button"),
  ]).toEqual([true, ["Route", "Unknown route", "a newer server's"], []]);
});

it("should show the route with its reasons and complexity", async () => {
  onABoardWith(aTaskInReview(), aFakeTask({ slug: "export-list-as-json", phase: "building", worktree: "~/.factory/worktrees/export-list-as-json" }));
  theFake().setTask("todo-cli", SORT, { route: { kind: "human", reasons: [MIGRATIONS], set_by_person: false }, complexity: "medium" });
  const routed = renderInApp(<TaskAside detail={await theFake().task("todo-cli", SORT)} readiness={READY} activity={[]} onShowDocument={() => {}} />);
  const lines = routeLines();
  routed.unmount();

  renderInApp(<TaskAside detail={await theFake().task("todo-cli", "export-list-as-json")} readiness={READY} activity={[]} onShowDocument={() => {}} />);

  expect([lines, screen.queryByRole("region", { name: "Route" })]).toEqual([["Route", "Needs a person", MIGRATIONS, "Complexity: medium", "Can merge alone"], null]);
});

it("should force a person on an auto route", async () => {
  onABoardWith(aTaskInReview());
  theFake().setTask("todo-cli", SORT, { route: { kind: "auto", reasons: [], set_by_person: false } });
  const user = await renderApp();
  await openTask(user, SORT_DESCRIPTION);

  await user.click(within(route()).getByRole("button", { name: "Needs a person" }));

  await waitFor(() => expect(routeLines()[1]).toEqual("Needs a person (set by you)"));
  expect(theFake().calls("setRoute")).toEqual([{ verb: "setRoute", args: ["todo-cli", SORT, "human"] }]);
});

it("should show a refused auto route as a notice", async () => {
  onABoardWith(aTaskInReview());
  const refusal = `the route stays human: ${MIGRATIONS}`;
  theFake().setTask("todo-cli", SORT, { route: { kind: "human", reasons: [MIGRATIONS], set_by_person: false } });
  theFake().refuse("setRoute", new Refusal(refusal, "human-route-required"));
  const { asked } = renderInApp(<TaskAside detail={await theFake().task("todo-cli", SORT)} readiness={READY} activity={[]} onShowDocument={() => {}} />);

  await userEvent.click(within(route()).getByRole("button", { name: "Can merge alone" }));

  await waitFor(() => expect(asked.notices).toEqual([refusal]));
  expect([asked.refusals, within(route()).getByRole("button", { name: "Can merge alone" })]).toEqual([[], expect.anything()]);
});

it("should open the worktree in VS Code", async () => {
  onABoardWith(aTaskStoppedByLint());
  const window = fakeDesktopWindow();
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.click(screen.getByRole("button", { name: "Open worktree in VS Code" }));

  await waitFor(() => expect(window.opened).toEqual(["vscode://file/~/.factory/worktrees/shell-completions"]));
});

it("should open the worktree over SSH if the server's host is set", async () => {
  onABoardWith(aTaskStoppedByLint());
  saveSettings({ serverAddress: undefined, sshHost: "lab" });
  const window = fakeDesktopWindow();
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.click(screen.getByRole("button", { name: "Open worktree in VS Code" }));

  await waitFor(() => expect(window.opened).toEqual(["vscode://vscode-remote/ssh-remote+lab/~/.factory/worktrees/shell-completions"]));
});

it("should say if the system fails to open the worktree", async () => {
  onABoardWith(aTaskStoppedByLint());
  fakeDesktopWindow(new Error("no application handles vscode: links"));
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.click(screen.getByRole("button", { name: "Open worktree in VS Code" }));

  expect(await screen.findByText("no application handles vscode: links")).toHaveRole("status");
});

it("should copy a cancelled task into a new task with its images", async () => {
  onABoardWith(aBacklogTask());
  await theFake().attach("todo-cli", "archive-done-todos", image("sketch.png"));
  await theFake().cancel("todo-cli", "archive-done-todos", false);
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Copy into a new task" }));

  const dialog = await screen.findByRole("dialog", { name: "New task" });
  expect(within(dialog).getByRole("textbox", { name: "What do you want?" })).toHaveValue(`${ARCHIVE}\n\n![sketch](sketch.png)`);
  expect(within(dialog).getByRole("button", { name: "Remove sketch.png" })).toBeInTheDocument();
  await user.click(within(dialog).getByRole("button", { name: "Add to backlog" }));
  await waitFor(() => expect(screen.queryByRole("dialog", { name: "New task" })).not.toBeInTheDocument());
  const copy = await theFake().task("todo-cli", "move-finished-todos-out-main-list");
  expect([copy.task.description, copy.attachments.map((attachment) => [attachment.name, attachment.media_type])]).toEqual([`${ARCHIVE}\n\n![sketch](01-sketch.png)`, [["01-sketch.png", "image/png"]]]);
});

it("should copy a cancelled task under the next free name if its words name a task that exists", async () => {
  onABoardWith(aBacklogTask());
  await theFake().add("todo-cli", "Keep the archive small.", "move-finished-todos-out-main-list");
  await theFake().cancel("todo-cli", "archive-done-todos", false);
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Copy into a new task" }));
  const dialog = await screen.findByRole("dialog", { name: "New task" });
  await user.click(within(dialog).getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog", { name: "New task" })).not.toBeInTheDocument());
  expect((await theFake().task("todo-cli", "move-finished-todos-out-main-list-2")).task.description).toEqual(ARCHIVE);
});

it("should copy a cancelled task without appending references it already has", async () => {
  onABoardWith(aBacklogTask());
  await theFake().edit("todo-cli", "archive-done-todos", `${ARCHIVE}\n![the sketch](01-sketch.png)`);
  theFake().setTitle("todo-cli", "archive-done-todos", ARCHIVE);
  await theFake().attach("todo-cli", "archive-done-todos", image("sketch.png"));
  await theFake().cancel("todo-cli", "archive-done-todos", false);
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Copy into a new task" }));

  const dialog = await screen.findByRole("dialog", { name: "New task" });
  expect(within(dialog).getByRole("textbox", { name: "What do you want?" })).toHaveValue(`${ARCHIVE}\n![the sketch](sketch.png)`);
  expect(within(dialog).getByRole("button", { name: "Remove sketch.png" })).toBeInTheDocument();
});

it("should copy two images of the same name under names of their own", async () => {
  onABoardWith(aBacklogTask());
  await theFake().attach("todo-cli", "archive-done-todos", image("image.png"));
  await theFake().attach("todo-cli", "archive-done-todos", image("image.png"));
  await theFake().cancel("todo-cli", "archive-done-todos", false);
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Copy into a new task" }));

  const dialog = await screen.findByRole("dialog", { name: "New task" });
  expect(within(dialog).getByRole("textbox", { name: "What do you want?" })).toHaveValue(`${ARCHIVE}\n\n![image](image.png)\n![image-2](image-2.png)`);
  expect(within(dialog).getByRole("button", { name: "Remove image.png" })).toBeInTheDocument();
  expect(within(dialog).getByRole("button", { name: "Remove image-2.png" })).toBeInTheDocument();
});

it("should copy a cancelled task without the images it cannot read", async () => {
  onABoardWith(aBacklogTask());
  await theFake().attach("todo-cli", "archive-done-todos", image("one.png"));
  const two = await theFake().attach("todo-cli", "archive-done-todos", image("two.png"));
  await theFake().cancel("todo-cli", "archive-done-todos", false);
  theFake().setDetail("todo-cli", "archive-done-todos", { images: { [two.name]: image("two.png") } });
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Copy into a new task" }));

  const dialog = await screen.findByRole("dialog", { name: "New task" });
  expect(within(dialog).getByText("Not every image could be copied.")).toBeInTheDocument();
  expect(within(dialog).queryByRole("button", { name: "Remove one.png" })).toBeNull();
  expect(within(dialog).getByRole("button", { name: "Remove two.png" })).toBeInTheDocument();
});

function onABoardWith(...tasks: FakeTask[]): void {
  startNewFake({ projects: [aFakeProject(tasks)], clock: fakeClock(TEST_NOW) });
}

/** A task the factory squashed into main on 7 December at 16:30, after a day of work. */
function aMergedTask(): FakeTask {
  return aFakeTask(
    { slug: "pin-todos", phase: "closed", pull_request_url: "https://github.com/sample/todo-cli/pull/41", updated_at: at(7, 16, 30) },
    {
      history: [
        entry(at(7, 14, 0), "created", "backlog", "backlog"),
        entry(at(7, 14, 1), "started", "backlog", "planning"),
        entry(at(7, 14, 7), "done", "planning", "ready-to-build"),
        entry(at(7, 15, 0), "done", "publishing", "review"),
        entry(at(7, 16, 0), "ready to merge", "review", "merging"),
        entry(at(7, 16, 30), "merged", "merging", "closed", "squash"),
      ],
      sessions: [aPaidSession("planning", 11.45)],
      pull_request_merged: true,
    },
  );
}

/** A task cancelled on 6 December at 10:05 while building. */
function aCancelledTask(): FakeTask {
  return aFakeTask(
    { slug: "drop-colours", phase: "cancelled", branch: "drop-colours", updated_at: at(6, 10, 5) },
    {
      history: [
        entry(at(6, 9, 0), "created", "backlog", "backlog"),
        entry(at(6, 9, 5), "started", "backlog", "planning"),
        entry(at(6, 9, 20), "done", "planning", "ready-to-build"),
        entry(at(6, 9, 25), "approved", "ready-to-build", "building"),
        entry(at(6, 10, 5), "cancelled", "building", "cancelled"),
      ],
      sessions: [aPaidSession("planning", 2)],
    },
  );
}

/** A day of December 2026, local time. */
function at(day: number, hours: number, minutes: number): string {
  return new Date(2026, 11, day, hours, minutes).toISOString();
}

/** A task of the backlog, added yesterday. */
function aBacklogTask(): FakeTask {
  return aFakeTask({ slug: "archive-done-todos", description: ARCHIVE, updated_at: days(1) }, { history: [entry(days(1), "created", "backlog", "backlog")] });
}

/** A task planned 25 minutes ago after one question, waiting for its plan to be approved. */
function aPlannedTask(): FakeTask {
  return aFakeTask(
    { slug: "add-due-dates", number: 4, description: DUE_DATES, phase: "ready-to-build", plan: "openspec/changes/add-due-dates", worktree: "~/.factory/worktrees/add-due-dates", updated_at: ago(25) },
    {
      asked: true,
      history: [
        entry(days(2), "created", "backlog", "backlog"),
        entry(ago(60), "started", "backlog", "planning"),
        entry(ago(52), "needs-human", "planning", "planning", "the planner has questions"),
        entry(ago(49), "answered", "planning", "planning", "Q1"),
        entry(ago(25), "done", "planning", "ready-to-build", "checks passed"),
      ],
    },
  );
}

/** A task stopped in building, its worktree left as the agent left it. */
function aTaskStoppedByLint(): FakeTask {
  return aFakeTask(
    {
      slug: "shell-completions",
      description: COMPLETIONS,
      phase: "building",
      blocked: "round cap reached in building; gate failed: lint",
      failed_gates: 3,
      failed_checks: "lint",
      worktree: "~/.factory/worktrees/shell-completions",
      branch: "shell-completions",
      updated_at: ago(4),
    },
    { asked: true, history: [entry(days(2), "created", "backlog", "backlog"), entry(ago(4), "needs-human", "building", "building", "round cap reached in building; gate failed: lint")] },
  );
}

/** A task in review whose pull request waits for its checks. */
function aTaskInReview(): FakeTask {
  return aFakeTask(
    { slug: SORT, description: SORT_DESCRIPTION, phase: "review", pull_request_url: "https://github.com/sample/todo-cli/pull/14", waiting_for: "checks", updated_at: ago(60) },
    { asked: true, audited: true, history: [entry(days(2), "created", "backlog", "backlog"), entry(ago(60), "done", "publishing", "review", "pull request open")] },
  );
}

/** A task in review whose pull request #48 failed a check, after four paid sessions ($33.60). */
function aTaskWithAPullRequest(): FakeTask {
  return aFakeTask(
    {
      slug: "tag-todos",
      phase: "review",
      pull_request_url: "https://github.com/sample/todo-cli/pull/48",
      waiting_for: "checks",
      pull_request_status: { state: "open", review: "none", up_to_date: true, checks: [{ name: "tests", result: "passed" }, { name: "ci green", result: "failed" }] },
      updated_at: ago(35),
    },
    {
      asked: true,
      audited: true,
      history: [entry(days(2), "created", "backlog", "backlog"), entry(ago(35), "done", "publishing", "review", "pull request open")],
      sessions: [aPaidSession("planning", 3.2), aPaidSession("building", 22.4), aPaidSession("verification", 6.1), aPaidSession("publishing", 1.9)],
    },
  );
}

function entry(at: string, event: string, from: Phase, to: Phase, note?: string): HistoryEntry {
  return { at, event, from, to, note };
}

function ago(minutes: number): string {
  return new Date(TEST_NOW.getTime() - minutes * 60_000).toISOString();
}

function days(count: number): string {
  return ago(count * 24 * 60);
}

/** The side on its own, with the task's activity. */
function renderAside(detail: TaskDetail, onShowDocument: (document: TaskDocument) => void = () => {}) {
  return renderInApp(<TaskAside detail={detail} readiness={READY} activity={activityItems(detail)} onShowDocument={onShowDocument} />);
}

function image(name: string): File {
  return new File([new Uint8Array([137, 80, 78, 71])], name, { type: "image/png" });
}

/** The side's "Route" section. */
function route(): HTMLElement {
  return screen.getByRole("region", { name: "Route" });
}

/** What the side's "Route" section says, line by line. */
function routeLines(): string[] {
  return Array.from(route().children).map((line) => line.textContent ?? "");
}

function aside(): HTMLElement {
  return screen.getByRole("complementary");
}

/** What the side's latest activity says, the latest first. */
function activityLines(): string[] {
  return within(activitySection())
    .getAllByRole("listitem")
    .map((entry) => entry.lastElementChild?.textContent ?? "");
}

function activitySection(): HTMLElement {
  return within(aside()).getByRole("heading", { name: "Activity" }).closest("section") ?? document.body;
}
