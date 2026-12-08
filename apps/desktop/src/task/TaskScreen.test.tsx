import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type AgentSession, type Comment, type Finding, type HistoryEntry, type Phase, type PlanFile, type ProjectBoard, type Question, type SchedulerStatus } from "../api/factory";
import type { FakeProject } from "../api/fake-project";
import type { FakeTask } from "../api/fake-task";
import { anArchivedFakeTask } from "../test-support/archived-fake-task-builder";
import { READY, TEST_NOW, WITHOUT_PLAYBOOKS, boardProject, boardTask, startNewFake, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { aPaidSession } from "../test-support/archived-fake-task-builder";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { openTask, renderApp } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { TaskScreen } from "./TaskScreen";

const CONFIG = "Read defaults from a config file in the home directory.";
const DUE_DATES = "Set a due date on a todo and see what is overdue.";
const JSON_FLAG = "A --json flag on the list command, for scripts.";
const COMPLETIONS = "Generate shell completions for bash, zsh and fish.";
const IMPORT = "Import todos from a CSV file.";
const PRIORITY = "Give each todo a priority and sort by it.";
const ARCHIVE = "Move finished todos out of the main list into an archive file.";
const TAGS = "Tag a todo and list by tag.";
const SORT = "A --sort created option on the list command.";
const TEMPLATES = "Start a todo from a saved template.";
const PINS = "Pin a todo to the top of the list.";
const RETRY = "Retry a failed download three times before giving up.";

it("should show the state card, the documents and the side", async () => {
  onABoardWith(aPlannedTask());
  await theFake().build("todo-cli", "add-due-dates");
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  expect([
    screen.getByRole("region", { name: "Agent running" }) !== null,
    current(),
    within(aside()).getByRole("heading", { level: 1 }).textContent,
  ]).toEqual([true, "Your request", expect.stringMatching(/^Set a due date/)]);
});

it("should not say where the task stands in the top bar", async () => {
  onABoardWith(aPlannedTask(), aTaskBeingBuilt());
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  const waiting = screen.getByRole("banner").textContent;
  await user.click(screen.getByRole("button", { name: "‹ Board" }));
  await openTask(user, JSON_FLAG);
  const building = screen.getByRole("banner").textContent;

  expect([waiting, building].map((text) => /Agent is building|Waiting on you|Waiting for an agent/.test(text ?? ""))).toEqual([false, false]);
});

it("should show the board's top bar with the board current", async () => {
  onABoardWith(aTaskWithOpenQuestions(), aPlannedTask(), aTaskBeingBuilt());
  const user = await renderApp();

  await openTask(user, CONFIG);

  const tab = within(screen.getByRole("navigation", { name: "Screens" })).getByRole("button", { name: /^Board/ });
  expect([tab.getAttribute("aria-current"), tab.textContent, screen.queryByRole("button", { name: /^Next/ }), screen.queryByText(/of \d+ waiting on you/)]).toEqual(["page", "Board2", null, null]);
});

it("should go back to the board from the breadcrumb", async () => {
  onABoardWith(aPlannedTask());
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  const crumbs = screen.getByRole("navigation", { name: "Breadcrumb" });
  const said = crumbs.textContent;

  await user.click(within(crumbs).getByRole("button", { name: "‹ Board" }));

  expect([said, screen.queryByRole("navigation", { name: "Breadcrumb" }), screen.queryByRole("button", { name: (name) => name.endsWith(DUE_DATES) })]).toEqual([expect.stringMatching(/^‹ Board\/#\d+$/), null, expect.anything()]);
});

it("should go back to the board from the board tab", async () => {
  onABoardWith(aPlannedTask());
  const user = await renderApp();
  await openTask(user, DUE_DATES);

  await user.click(within(screen.getByRole("navigation", { name: "Screens" })).getByRole("button", { name: /^Board/ }));

  expect([screen.queryByRole("navigation", { name: "Breadcrumb" }), screen.queryByRole("button", { name: (name) => name.endsWith(DUE_DATES) })]).toEqual([null, expect.anything()]);
});

it("should show the document list on a backlog task", async () => {
  onABoardWith(aBacklogTask());
  const user = await renderApp();

  await openTask(user, ARCHIVE);

  const proposal = within(documents()).getByRole("button", { name: /^Proposal/ });
  expect([documentRows(), current(), proposal.hasAttribute("disabled")]).toEqual([["Your request", "Proposal after planning", "Activity"], "Your request", true]);
});

it("should go back to the archive from an archived task", async () => {
  onABoardWith(anArchivedTask());
  const { asked } = renderInApp(<TaskScreen slug="add-done-command" projects={[emptyProject()]} project={emptyProject()} from="archive" onProject={() => {}} />);

  await userEvent.click(within(await screen.findByRole("navigation", { name: "Breadcrumb" })).getByRole("button", { name: "‹ Archive" }));

  expect(asked.routes).toEqual([{ name: "archive" }]);
});

it("should show a question in the needs you card", async () => {
  onABoardWith(aTaskWithOpenQuestions());
  const user = await renderApp();

  await openTask(user, CONFIG);

  const card = needsYou();
  expect([
    within(card).getByText("Needs you · planning is paused") !== null,
    within(card).getByText(/^asked .* ago · questions 2–4$/) !== null,
    within(card).getAllByRole("radio").length > 3,
    within(card).getAllByText("· recommended").length,
    Array.from(card.querySelectorAll("details")).every((details) => !details.open),
  ]).toEqual([true, true, true, expect.any(Number), true]);
});

it("should send the recommended answer and go back to the board", async () => {
  onABoardWith(aTaskWithOpenQuestions());
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(screen.getByRole("button", { name: "Send answers, resume planning" }));

  expect(await screen.findByText("Answers sent. An agent resumed planning.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "config-file-support");
  expect(detail.questions.map((question) => [question.status, question.answer === question.recommendation])).toContainEqual(["answered", true]);
  expect(screen.getByRole("button", { name: "New task" })).toBeInTheDocument();
});

it("should open the earlier answers", async () => {
  onABoardWith(aTaskWithOpenQuestions());
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(screen.getByRole("button", { name: "1 earlier answer" }));

  expect(current()).toMatch(/^Questions/);
});

it("should add a note and an image to an answer", async () => {
  onABoardWith(aTaskWithOpenQuestions());
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(screen.getByRole("button", { name: "Add a note or image" }));
  await user.type(screen.getByLabelText("Anything else for the agent? (optional)"), "Keep it small");
  await user.upload(within(needsYou()).getByLabelText("Add images"), image("note.png"));
  await user.click(screen.getByRole("button", { name: "Send answers, resume planning" }));

  expect(await screen.findByText("Answers sent. An agent resumed planning.")).toHaveRole("status");
  expect((await theFake().task("todo-cli", "config-file-support")).attachments.map((attachment) => attachment.name)).toEqual(["01-note.png"]);
});

it("should start fresh when the need changes", async () => {
  onABoardWith(aTaskWithOpenQuestions());
  const user = await renderApp();
  await openTask(user, CONFIG);
  await user.click(screen.getByRole("button", { name: "Add a note or image" }));

  await theFake().answer("todo-cli", "config-file-support", { questions: { Q2: "a", Q3: "a", Q4: "a" }, findings: {}, comment: "" });

  await screen.findByRole("region", { name: "Agent running" });
  expect(screen.queryByLabelText("Anything else for the agent? (optional)")).not.toBeInTheDocument();
});

it("should decide findings from the needs you card", async () => {
  onABoardWith(aTaskWithFindingsToDecide());
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await user.click(within(needsYou()).getByRole("button", { name: /^Send decisions/ }));

  expect(await screen.findByText(/^Decisions sent\./)).toHaveRole("status");
});

it("should approve the plan from the needs you card", async () => {
  onABoardWith(aPlannedTask());
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  const before = [within(needsYou()).getByText("Needs you · the plan waits for your verdict") !== null, current()];

  await user.click(within(needsYou()).getByRole("button", { name: "Approve plan, start building" }));

  expect(await screen.findByText("Plan approved. An agent started building.")).toHaveRole("status");
  expect([before, (await boardTask("add-due-dates")).phase]).toEqual([[true, "Proposal"], "building"]);
});

it("should send the plan back with feedback and images", async () => {
  onABoardWith(aPlannedTask());
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  expect(screen.getByRole("button", { name: "Send feedback, plan again" })).toBeDisabled();

  await user.type(screen.getByLabelText("Or send it back"), "Like this mockup");
  await user.upload(within(needsYou()).getByLabelText("Add images"), image("mockup.png"));
  await user.click(screen.getByRole("button", { name: "Send feedback, plan again" }));

  expect(await screen.findByText("Feedback sent. The task is back in Planning.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "add-due-dates");
  expect([detail.task.phase, detail.attachments.map((attachment) => attachment.name)]).toEqual(["planning", ["01-mockup.png"]]);
});

it("should fail to approve the plan if the factory refuses", async () => {
  onABoardWith(aPlannedTask());
  theFake().refuse("build", new Refusal("the plan does not validate"));
  const user = await renderApp();
  await openTask(user, DUE_DATES);

  await user.click(screen.getByRole("button", { name: "Approve plan, start building" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("the plan does not validate");
  expect(screen.getByRole("button", { name: "Approve plan, start building" })).toBeEnabled();
});

it("should approve a pull request from the needs you card", async () => {
  onABoardWith(aPullRequestToApprove());
  const user = await renderApp();
  await openTask(user, TEMPLATES);

  await user.click(within(needsYou()).getByRole("button", { name: "Approve" }));

  expect(await within(needsYou()).findByRole("button", { name: "Approved, merging soon" })).toBeDisabled();
  expect(theFake().calls()).toEqual([{ verb: "approve", args: ["todo-cli", "todo-templates"] }]);
});

it("should close a task blocked in merging if merged", async () => {
  startNewFake({
    projects: [
      aYarrtubeProject([
        aFakeTask(
          { slug: "cache-channel-thumbnails", phase: "merging", blocked: "merge failed: Head branch was modified", pull_request_url: "https://github.com/sample/yarrtube/pull/31" },
          { asked: true, audited: true, pull_request_merged: true },
        ),
      ]),
    ],
    clock: fakeClock(TEST_NOW),
  });
  const { asked } = renderInApp(<TaskScreen slug="cache-channel-thumbnails" projects={[]} project={await boardProject("yarrtube")} onProject={() => {}} />, "yarrtube");

  await userEvent.click(await screen.findByRole("button", { name: "Close if merged" }));

  await waitFor(() => expect(asked.notices).toEqual(["Pull request merged. Task closed."]));
});

it("should answer a blocked task from the needs you card", async () => {
  onABoardWith(aTaskStoppedByLint());
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.type(within(needsYou()).getByLabelText("Comment for the agent (optional)"), "Remove the unused import");
  await user.click(within(needsYou()).getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByText("Answer sent. An agent resumed building.")).toHaveRole("status");
  expect(screen.getByRole("button", { name: "New task" })).toBeInTheDocument();
  const detail = await theFake().task("todo-cli", "shell-completions");
  expect([detail.task.blocked, detail.task.failed_gates, detail.task.agent_running, [...detail.history].reverse().find((entry) => entry.event === "answered")?.note]).toEqual([
    undefined,
    0,
    true,
    "Remove the unused import",
  ]);
});

it("should answer a blocked task with the images picked", async () => {
  onABoardWith(aTaskStoppedByLint());
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.upload(within(needsYou()).getByLabelText("Add images"), image("error.png"));
  await user.click(screen.getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByText("Answer sent. An agent resumed building.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "shell-completions");
  expect([detail.task.blocked, detail.attachments.map((attachment) => attachment.name)]).toEqual([undefined, ["01-error.png"]]);
});

it("should keep the comment and the images if an image is refused", async () => {
  onABoardWith(aTaskStoppedByLint());
  theFake().refuse("attach", new Refusal("cannot attach images to a task in building"));
  const { blocked } = await boardTask("shell-completions");
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.type(screen.getByLabelText("Comment for the agent (optional)"), "See the error");
  await user.upload(within(needsYou()).getByLabelText("Add images"), image("error.png"));
  await user.click(screen.getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("cannot attach images to a task in building");
  expect([
    screen.getByLabelText<HTMLTextAreaElement>("Comment for the agent (optional)").value,
    within(needsYou()).getAllByRole("img").map((thumbnail) => thumbnail.getAttribute("alt")),
    (await boardTask("shell-completions")).blocked,
  ]).toEqual(["See the error", ["error.png"], blocked]);
});

it("should fail to answer a blocked task if the factory refuses", async () => {
  onABoardWith(aTaskStoppedByLint());
  theFake().refuse("answer", new Refusal("task is not blocked"));
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.click(screen.getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("task is not blocked");
  expect(screen.getByRole("button", { name: "Answer and resume building" })).toBeEnabled();
});

it("should decide a plan gap from the needs you card", async () => {
  onABoardWith(aTaskWithFindingsToDecide());
  await sendBackForAPlanGap();
  const user = await renderApp();

  await openTask(user, PRIORITY);

  const overview = needsYou();
  expect([
    within(overview).queryByRole("heading", { level: 1 })?.textContent,
    within(overview).queryByRole("heading", { name: "To decide" })?.closest("section")?.textContent,
    within(overview).queryByText(CODE_KEPT) !== null,
    within(overview).queryByRole("button", { name: "Run the checks now" }),
    within(overview).queryByRole("region", { name: "Your decision" }) !== null,
    screen.queryByRole("heading", { name: "Agent sessions" }),
  ]).toEqual([`Sent back from Verification: the plan must change`, `To decide${REASON}`, true, null, true, null]);
});

it("should send the decision on a plan gap to the planner", async () => {
  onABoardWith(aTaskWithFindingsToDecide());
  await sendBackForAPlanGap();
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await user.type(screen.getByLabelText("Your decision for the planner"), "Keep --priority, the name the repo uses");
  await user.click(screen.getByRole("button", { name: "Send decision, plan again" }));

  expect(await screen.findByText("Decision sent. An agent resumed planning.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "priority-levels");
  const answered = [...detail.history].reverse().find((entry) => entry.event === "answered");
  expect([detail.task.phase, detail.task.blocked, answered?.note]).toEqual(["planning", undefined, "Keep --priority, the name the repo uses"]);
});

it("should fail to send a decision on a plan gap if none is written", async () => {
  onABoardWith(aTaskWithFindingsToDecide());
  await sendBackForAPlanGap();
  const user = await renderApp();
  await openTask(user, PRIORITY);
  const send = screen.getByRole("button", { name: "Send decision, plan again" });
  const empty = send.hasAttribute("disabled");

  await user.type(screen.getByLabelText("Your decision for the planner"), "   ");
  await user.click(send);

  expect([empty, send.hasAttribute("disabled"), (await boardTask("priority-levels")).blocked]).toEqual([true, true, `plan gap: ${REASON}`]);
});

it("should show the running agent with its live tail", async () => {
  onABoardWith(aTaskBeingBuilt());
  const user = await renderApp();
  await openTask(user, JSON_FLAG);
  const card = screen.getByRole("region", { name: "Agent running" });

  expect(await within(card).findByRole("list", { name: "Live tail" })).toBeInTheDocument();
  expect([
    within(card).getByText(/^Building agent running/).textContent,
    within(card).getByText("You'll be asked only if the build gets stuck.") !== null,
    screen.queryByRole("button", { name: "Stop agent" }),
  ]).toEqual([expect.stringMatching(/^Building agent running · .*plan task 3 of 5$/), true, null]);
});

it("should open the full log", async () => {
  onABoardWith(aTaskBeingBuilt());
  const user = await renderApp();
  await openTask(user, JSON_FLAG);

  await user.click(screen.getByRole("button", { name: "Full log" }));

  expect(screen.getByRole("dialog", { name: "Agent session" })).toBeInTheDocument();
});

it("should stop following the log once the agent ends", async () => {
  onABoardWith(aTaskBeingBuilt());
  const user = await renderApp();
  await openTask(user, JSON_FLAG);
  const log = (await boardTask("export-list-as-json")).current_log ?? "";
  const following = () => theFake().following("todo-cli", "export-list-as-json", log);
  await waitFor(() => expect(following()).toBe(1));

  theFake().setTask("todo-cli", "export-list-as-json", { agent_running: false, current_log: undefined });

  await waitFor(() => expect(screen.queryByRole("region", { name: "Agent running" })).not.toBeInTheDocument());
  expect(following()).toBe(0);
});

it("should start planning a backlog task and stay", async () => {
  onABoardWith(aBacklogTask());
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(screen.getByRole("button", { name: "Start planning" }));

  expect(await screen.findByRole("region", { name: "Agent running" })).toBeInTheDocument();
});

it("should not start planning while the project is not ready", async () => {
  startNewFake({ projects: [aFakeProject([aBacklogTask()], { readiness: WITHOUT_PLAYBOOKS })], clock: fakeClock(TEST_NOW) });
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  const card = screen.getByRole("region", { name: "Not started" });
  expect([
    within(card).getByRole("button", { name: "Start planning" }).hasAttribute("disabled"),
    within(card).getAllByRole("listitem").map((item) => item.textContent),
  ]).toEqual([true, WITHOUT_PLAYBOOKS.missing]);
});

it("should bring back the request of a backlog task after all activity", async () => {
  onABoardWith(aBacklogTask());
  const user = await renderApp();
  await openTask(user, ARCHIVE);
  await user.click(within(aside()).getByRole("button", { name: "All activity ▸" }));
  const opened = within(screen.getByRole("main")).queryByRole("heading", { name: "Activity" }) !== null;

  await select(user, "Your request");

  expect([opened, within(screen.getByRole("main")).queryByRole("heading", { name: "Your request" }) !== null]).toEqual([true, true]);
});

it("should start the agent of an idle task", async () => {
  startNewFake({ projects: [aFakeProject([aBacklogTask()]), aYarrtubeProject([aTaskThatCouldNotRun()])], clock: fakeClock(TEST_NOW), scheduler: EMPTY_QUEUE });
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "1 waiting in yarrtube" }));
  await openTask(user, RETRY);

  await user.click(within(standing()).getByRole("button", { name: "Start agent" }));

  expect(await screen.findByRole("region", { name: "Agent running" })).toBeInTheDocument();
});

it("should say the project is not ready", async () => {
  startNewFake({
    projects: [aFakeProject([aBacklogTask()]), aYarrtubeProject([aTaskThatCouldNotRun()], { readiness: WITHOUT_PLAYBOOKS })],
    clock: fakeClock(TEST_NOW),
    scheduler: EMPTY_QUEUE,
  });
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "1 waiting in yarrtube" }));

  await openTask(user, RETRY);

  expect([
    within(standing()).getByRole("heading").textContent,
    within(standing()).getAllByRole("listitem").map((item) => item.textContent),
    screen.queryByRole("button", { name: "Start agent" }),
  ]).toEqual(["The project is not ready", WITHOUT_PLAYBOOKS.missing, null]);
});

it("should say where a queued task waits", async () => {
  onABoardWith(
    aFakeTask({ slug: "todo-notes", phase: "planning", worktree: "~/.factory/worktrees/todo-notes" }),
    aFakeTask({ slug: "undo-last-command", phase: "building", worktree: "~/.factory/worktrees/undo-last-command" }, { asked: true }),
  );
  const entry = (task: string) => ({ project: "todo-cli", task, waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: undefined });
  theFake().setScheduler({ max_agents: 1, running: [], queue: [entry("todo-notes"), entry("undo-last-command")], usage_limit_resets_at: undefined });
  renderInApp(<TaskScreen slug="undo-last-command" projects={[]} project={await boardProject("todo-cli")} onProject={() => {}} />);

  expect(await screen.findByText("2 of 2 in the queue. An agent starts on it when one is free.")).toBeInTheDocument();
});

it("should check a task in review now", async () => {
  onABoardWith(aTaskInReview());
  renderInApp(<TaskScreen slug="sort-by-created-date" projects={[]} project={await boardProject("todo-cli")} onProject={() => {}} />);

  await userEvent.click(await screen.findByRole("button", { name: "Check now" }));

  await waitFor(() => expect(theFake().calls()).toEqual([{ verb: "run", args: ["todo-cli", "sort-by-created-date"] }]));
});

it("should show a merged task's outcome and figures", async () => {
  onTheDay(7, aMergedTask());
  const user = await renderApp();

  await openTask(user, PINS);

  const card = outcome();
  expect([
    ["✓ Merged", "7 Dec 16:30 · squashed into main · worktree and branch removed", "1 h 16 m", "$11.45", "9 findings", "all decided"].map((text) => within(card).queryByText(text) !== null),
    within(card).queryByRole("link", { name: /^Open PR/ }) !== null,
    screen.getByRole("main").textContent?.match(/Closed/g)?.length ?? 0,
  ]).toEqual([[true, true, true, true, true, true], true, 0]);
});

it("should show a cancelled task's outcome", async () => {
  onTheDay(
    6,
    aFakeTask(
      { slug: "pin-todos", description: PINS, phase: "cancelled", kept_branch: "pin-todos", updated_at: at(6, 10) },
      { history: [entry(at(6, 9), "created", "backlog", "backlog"), entry(at(6, 10), "cancelled", "building", "cancelled")] },
    ),
  );
  const user = await renderApp();

  await openTask(user, PINS);

  const card = outcome();
  expect([within(card).queryByText("✕ Cancelled") !== null, within(card).queryByText("by you · 6 Dec · branch kept") !== null, within(card).queryByRole("link")]).toEqual([true, true, null]);
});

it("should say branch kept for a task cancelled at work", async () => {
  onTheDay(6, aCancelledTask({ kept_branch: "pin-todos" }, "building"));
  const user = await renderApp();

  await openTask(user, PINS);

  expect(within(outcome()).queryByText("by you · 6 Dec · branch kept")).not.toBeNull();
});

it("should not say branch kept for a task cancelled in the backlog", async () => {
  onTheDay(6, aCancelledTask({}, "backlog"));
  const user = await renderApp();

  await openTask(user, PINS);

  expect([within(outcome()).queryByText("by you · 6 Dec") !== null, within(outcome()).queryByText(/branch kept/)]).toEqual([true, null]);
});

it("should open the pull request from the closed card", async () => {
  onTheDay(7, aMergedTask());
  const window = fakeDesktopWindow();
  const user = await renderApp();
  await openTask(user, PINS);

  await user.click(within(outcome()).getByRole("link", { name: /^Open PR/ }));

  await waitFor(() => expect(window.opened).toEqual(["https://github.com/sample/todo-cli/pull/31"]));
});

it("should read a merged task's tasks from the archive", async () => {
  onTheDay(7, aMergedTask());
  const window = fakeDesktopWindow();
  const user = await renderApp();
  await openTask(user, PINS);

  await select(user, "Tasks 2 of 2");

  const shown = shownDocument("Tasks");
  expect([
    within(shown).queryByText("Read from openspec/changes/archive/2026-12-07-pin-todos/ on main.") !== null,
    within(shown).queryByText("tasks.md · 2 of 2 done") !== null,
  ]).toEqual([true, true]);
  await user.click(within(shown).getByRole("link", { name: "Open on GitHub" }));
  await waitFor(() => expect(window.opened).toEqual(["https://github.com/sample/todo-cli/blob/main/openspec/changes/archive/2026-12-07-pin-todos/tasks.md"]));
});

it("should list the plan as not found if a merged task has none", async () => {
  onTheDay(7, aMergedTask({ plan_files: [], plan_source: undefined }));
  const user = await renderApp();

  await openTask(user, PINS);

  const rows = ["Proposal", "Design", "Specs", "Tasks"].map((label) => within(documents()).getByRole("button", { name: new RegExp(`^${label}`) }));
  expect(rows.map((row) => [row.textContent, row.hasAttribute("disabled")])).toEqual(["Proposal", "Design", "Specs", "Tasks"].map((label) => [`${label} not found`, true]));
});

it("should offer no move on an archived task", async () => {
  onABoardWith(anArchivedTask());
  renderInApp(<TaskScreen slug="add-done-command" projects={[]} project={emptyProject()} onProject={() => {}} />);

  const card = await screen.findByRole("region", { name: "Outcome" });

  expect(within(card).queryAllByRole("button")).toEqual([]);
});

it("should show a task in a phase the app does not know where it stands, with no move, even stopped on questions", async () => {
  onABoardWith(aFakeTask({ slug: "triaged", phase: "unknown", waits_on: "human", blocked: "1 question(s) for you", open_questions: 1 }));
  renderInApp(<TaskScreen slug="triaged" projects={[]} project={emptyProject()} onProject={() => {}} />);

  const card = await screen.findByRole("region", { name: "Where it stands" });

  expect([within(card).getByRole("heading").textContent, within(card).queryAllByRole("button"), screen.queryByRole("region", { name: "Needs you" })]).toEqual(["Unknown", [], null]);
});

it("should list only the documents a task has with their counts", async () => {
  onABoardWith(aTaskBeingBuilt());
  const user = await renderApp();

  await openTask(user, JSON_FLAG);

  await waitFor(() =>
    expect(documentRows()).toEqual(["Your request", "Proposal", "Design", "Specs 1", "Tasks 2 of 5", "Questions none", "Findings none yet", "Checks not run yet", expect.stringMatching(/^Cost and tokens /), "Sessions and logs 2", "Activity"]),
  );
});

it("should mark the selected document and grey placeholders", async () => {
  onABoardWith(aTaskBeingBuilt(), aTaskWithOpenQuestions());
  const user = await renderApp();
  await openTask(user, JSON_FLAG);
  const muted = ["Questions", "Findings"].map((label) => within(documents()).getByRole("button", { name: new RegExp(`^${label}`) }).lastElementChild?.className);

  await select(user, "Tasks 2 of 5");
  const selected = current();
  await user.click(screen.getByRole("button", { name: "‹ Board" }));
  await openTask(user, CONFIG);
  const open = within(documents()).getByRole("button", { name: /^Questions/ }).lastElementChild;

  expect([muted, selected, open?.textContent?.trim(), open?.className]).toEqual([
    ["small document-count tone-muted", "small document-count tone-muted"],
    "Tasks",
    expect.stringMatching(/^\d+ open · \d+$/),
    "small document-count tone-human",
  ]);
});

it("should open on the proposal of a plan waiting for approval", async () => {
  onABoardWith(aPlannedTask());
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  expect(current()).toBe("Proposal");
});

it("should open on your request otherwise", async () => {
  onABoardWith(aTaskWithOpenQuestions());
  const user = await renderApp();

  await openTask(user, CONFIG);

  expect(current()).toBe("Your request");
});

it("should keep the selected document while the task updates", async () => {
  onABoardWith(aTaskBeingBuilt());
  const user = await renderApp();
  await openTask(user, JSON_FLAG);
  await select(user, "Activity");

  theFake().setTitle("todo-cli", "export-list-as-json", "JSON output for scripts");

  await waitFor(() => expect(screen.getByTitle(JSON_FLAG)).toHaveTextContent("JSON output for scripts"));
  expect(current()).toBe("Activity");
});

it("should keep the selected document if a read of the task fails", async () => {
  onABoardWith(aTaskWithFindingsToDecide());
  const user = await renderApp();
  await openTask(user, PRIORITY);
  await select(user, "Design");

  theFake().refuse("task", new Refusal("the factory is restarting"));
  theFake().setTitle("todo-cli", "priority-levels", "Priorities");
  await screen.findByText("the factory is restarting");
  theFake().allow("task");
  theFake().setTitle("todo-cli", "priority-levels", "Priority levels");
  await screen.findByRole("navigation", { name: "Documents" });

  expect(current()).toBe("Design");
});

it("should select the proposal when the plan is written", async () => {
  onABoardWith(aPlannedTask());
  await theFake().feedback("todo-cli", "add-due-dates", "Accept words like tomorrow");
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  await select(user, "Sessions and logs");

  act(() => theFake().finishAgent("todo-cli", "add-due-dates"));

  await waitFor(() => expect(current()).toBe("Proposal"));
});

it("should fall back to your request when the document goes", async () => {
  onABoardWith(aTaskWithFindingsToDecide());
  const user = await renderApp();
  await openTask(user, PRIORITY);
  await select(user, "Design");

  theFake().setDetail("todo-cli", "priority-levels", { plan_files: [] });

  await waitFor(() => expect(current()).toBe("Your request"));
});

it("should show the task list grouped with its progress", async () => {
  onABoardWith(aTaskBeingBuilt());
  const user = await renderApp();
  await openTask(user, JSON_FLAG);

  await select(user, "Tasks");

  const group = within(shownDocument("Tasks")).getByRole("region", { name: "Walking skeleton" });
  expect([
    within(group).getAllByRole("checkbox").map((box) => (box as HTMLInputElement).checked),
    within(shownDocument("Tasks")).getByRole("progressbar").getAttribute("value"),
  ]).toEqual([[true, true, false, false, false], "2"]);
});

it("should follow ticks while the agent builds", async () => {
  onABoardWith(aTaskBeingBuilt());
  const user = await renderApp();
  await openTask(user, JSON_FLAG);
  await select(user, "Tasks");
  const detail = await theFake().task("todo-cli", "export-list-as-json");
  const plan_files = detail.plan_files.map((file) => ({ ...file, markdown: file.markdown.split("- [ ]").join("- [x]") }));

  theFake().setDetail("todo-cli", "export-list-as-json", { plan_files });

  await waitFor(() => expect(documentRows()).toContain("Tasks 5 of 5"));
  expect(within(shownDocument("Tasks")).getByRole("progressbar").getAttribute("value")).toBe("5");
});

it("should list every question with its answer", async () => {
  onABoardWith(aTaskWithOpenQuestions());
  const user = await renderApp();
  await openTask(user, CONFIG);

  await select(user, "Questions 3 open · 4");

  expect(within(shownDocument("Questions")).getAllByRole("listitem").map((row) => row.textContent)).toEqual([
    "Q1Where should the file live?In ~/.config/todo/, following XDG.",
    "Q2Which format should the config file use?Not answered yet",
    "Q3What wins when a flag and the config file disagree?Not answered yet",
    "Q4Which settings should the first version support?Not answered yet",
  ]);
});

it("should show the findings table", async () => {
  onABoardWith(aTaskWithFindingsToDecide());
  await theFake().answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "leave" }, comment: "" });
  const user = await renderApp();

  await openTask(user, PRIORITY);

  await select(user, /^Findings/);

  const findings = within(shownDocument("Findings")).getByRole("heading", { name: "Findings of verification · 5" }).closest("section");
  expect(within(findings!).getAllByRole("row").map((row) => row.lastElementChild?.textContent)).toEqual(["Status", "Fixed", "To fix", "Fixed", "Left", "Left"]);
});

it("should list gate rounds in checks and say not run yet", async () => {
  onABoardWith(aTaskBeingBuilt(), aTaskStoppedByLint());
  const user = await renderApp();
  await openTask(user, JSON_FLAG);
  await select(user, /^Checks/);
  const none = within(shownDocument("Checks")).getByText("The checks have not run yet.") !== null;
  await user.click(screen.getByRole("button", { name: "‹ Board" }));

  await openTask(user, COMPLETIONS);
  await select(user, /^Checks/);

  expect([none, (await within(shownDocument("Checks")).findAllByRole("button", { name: "Checks failed: lint" })).length > 0, screen.getByRole("button", { name: /^Checks 1 failing/ }) !== null]).toEqual([true, true, true]);
});

it("should say what the branch changes", async () => {
  startNewFake({ projects: [aProjectWithAPullRequest()], clock: fakeClock(TEST_NOW) });
  const user = await renderApp();
  await openTask(user, TAGS);

  await select(user, "Changes 14 files");

  expect(within(shownDocument("Changes")).getByText("14 files changed, +220 −31")).toBeInTheDocument();
});

it("should show the pull request and its comments", async () => {
  startNewFake({ projects: [aProjectWithAPullRequest()], clock: fakeClock(TEST_NOW) });
  const user = await renderApp();
  await openTask(user, TAGS);

  await select(user, "Pull request #48");

  const shown = shownDocument("Pull request");
  expect(await within(shown).findByRole("heading", { name: "Comments on the pull request · 2" })).toBeInTheDocument();
  expect(within(shown).getByRole("region", { name: "Pull request #48" })).toBeInTheDocument();
});

it("should list the comments of the pull request with their outcomes", async () => {
  onABoardWith(aTaskInReview());
  theFake().setComments("todo-cli", "sort-by-created-date", REVIEW_COMMENTS);
  const user = await renderApp();

  await openTask(user, SORT);
  await select(user, "Pull request #14");

  const comments = (await screen.findByRole("heading", { name: "Comments on the pull request · 3" })).closest("section")!;
  expect(within(comments).getAllByRole("listitem").map((comment) => Array.from(comment.children).map((line) => line.textContent))).toEqual([
    ["alice · src/todo.rs:42", "Call it created_at.", "Done: renamed"],
    ["coderabbit bot", "Export as CSV too?", "Follow-up export-todos-csv: split later"],
    ["bob", "Looks good, one nit.", "Waiting for the agent"],
  ]);
});

it("should open the follow-up task of a comment", async () => {
  onABoardWith(aTaskInReview());
  theFake().setComments("todo-cli", "sort-by-created-date", REVIEW_COMMENTS);
  const { asked } = renderInApp(<TaskScreen slug="sort-by-created-date" projects={[]} project={await boardProject("todo-cli")} onProject={() => {}} />);

  await userEvent.click(await screen.findByRole("button", { name: "Pull request #14" }));
  await userEvent.click(await screen.findByRole("button", { name: "Follow-up export-todos-csv: split later" }));

  expect(asked.routes).toEqual([{ name: "task", slug: "export-todos-csv" }]);
});

it("should show cost and tokens per phase", async () => {
  onABoardWith(aPlannedTask());
  const session = (phase: "planning" | "building", seconds: number, cost: number | undefined): AgentSession => ({
    at: "2026-12-01T10:00:00+00:00",
    phase,
    log: `logs/${phase}-${seconds}.jsonl`,
    ended: "the agent ended",
    seconds,
    outcome: "done",
    usage: cost === undefined ? undefined : { cost_usd: cost, output_tokens: 60_000, cache_write_tokens: 1_250_000 },
  });
  theFake().setDetail("todo-cli", "add-due-dates", { sessions: [session("planning", 300, 1.5), session("building", 3900, 7.4), session("planning", 420, 2.73), session("building", 0, undefined)] });
  renderInApp(<TaskScreen slug="add-due-dates" projects={[emptyProject()]} project={emptyProject()} onProject={() => {}} />);

  await userEvent.click(await screen.findByRole("button", { name: "Cost and tokens $11.63+" }));

  const rows = Array.from(shownDocument("Cost and tokens").querySelectorAll(".usage .usage-head")).map((row) => row.textContent);
  expect([rows, shownDocument("Cost and tokens").querySelector(".usage-tokens")?.textContent]).toEqual([
    ["Planning · 12 m · $4.23", "Building · 1 h 5 m · $7.40+", "Total · 1 h 17 m · $11.63+"],
    "120.0k output · 2.5M cache write",
  ]);
});

it("should list the timeline in sessions and logs", async () => {
  onABoardWith(aTaskWithOpenQuestions());
  const user = await renderApp();
  await openTask(user, CONFIG);

  await select(user, /^Sessions and logs/);

  expect(await within(shownDocument("Sessions and logs")).findByRole("list", { name: "Timeline" })).toBeInTheDocument();
});

it("should list the activity by day", async () => {
  const now = new Date(2026, 11, 4, 12, 0);
  startNewFake({ projects: [aFakeProject([aPlannedTask(now)])], clock: fakeClock(now) });
  await theFake().build("todo-cli", "add-due-dates");
  const user = await renderApp();
  await openTask(user, DUE_DATES);

  await select(user, "Activity");

  expect(days(shownDocument("Activity"))).toEqual([
    [
      "Today",
      [
        ["12:00", "Agent", "Building agent · running for <1 m"],
        ["12:00", "You", "You approved the plan."],
        ["11:35", "Factory", "Moved to Ready to build: checks passed."],
        ["11:11", "You", "You answered: Q1."],
        ["11:08", "Factory", "Stopped for you: the planner has questions."],
        ["11:00", "You", "You started planning."],
      ],
    ],
    ["2 Dec", [["12:00", "You", "Task added to the backlog."]]],
  ]);
});

it("should show failed attempts in a row as one group", async () => {
  onABoardWith(aTaskThatFailedThreeRuns());
  const user = await renderApp();
  await openTask(user, IMPORT);

  await select(user, "Activity");

  const activity = shownDocument("Activity");
  const group = activityRows(activity).find((row) => row.textContent?.includes("failed attempts"));
  expect([
    group?.querySelector(".activity-text")?.textContent,
    group?.classList.contains("tone-danger"),
    within(group!).getByRole("button", { name: "Show attempts" }).getAttribute("aria-expanded"),
    activity.textContent?.includes("/home/"),
  ]).toEqual([expect.stringMatching(/^3 failed attempts in Building · \d\d:\d\d to \d\d:\d\d · exited with status 1$/), true, "false", false]);
});

it("should expand a group of failed attempts", async () => {
  onABoardWith(aTaskThatFailedThreeRuns());
  const user = await renderApp();
  await openTask(user, IMPORT);
  await select(user, "Activity");

  await user.click(within(shownDocument("Activity")).getByRole("button", { name: "Show attempts" }));

  const attempts = within(shownDocument("Activity")).getByRole("list", { name: "Attempts" });
  expect(within(attempts).getAllByRole("listitem").map((row) => row.querySelector(".activity-text")?.textContent)).toEqual([
    "Building agent · 1m 0s · exited with status 1",
    "Building agent · 1m 0s · exited with status 1",
    "Building agent · 1m 0s · exited with status 1",
  ]);
});

it("should say the reason of a plan gap once in the activity", async () => {
  onABoardWith(aTaskWithFindingsToDecide());
  await sendBackForAPlanGap();
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await select(user, "Activity");

  const activity = shownDocument("Activity");
  expect([activityTexts(activity).slice(0, 3), activity.textContent?.split(REASON).length]).toEqual([
    [`Back to Planning for a gap in the plan: ${REASON}.`, "Verification agent · 0m 6s · reported a gap in the plan", "You answered: F2=fix, F4=plan."],
    2,
  ]);
});

it("should cut a long note in the activity behind more", async () => {
  onABoardWith(aPlannedTask());
  const feedback = "Accept relative dates. ".repeat(14).slice(0, 300);
  await theFake().feedback("todo-cli", "add-due-dates", feedback);
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  await select(user, "Activity");
  const feedbackRow = () => activityRows(shownDocument("Activity")).find((row) => row.textContent?.includes("You sent the plan back"));
  const seen = [feedbackRow()?.querySelector(".grow")?.textContent];

  await user.click(within(feedbackRow()!).getByRole("button", { name: "more" }));
  seen.push(feedbackRow()?.querySelector(".grow")?.textContent);
  await user.click(within(feedbackRow()!).getByRole("button", { name: "less" }));
  seen.push(feedbackRow()?.querySelector(".grow")?.textContent);

  expect(seen).toEqual([`You sent the plan back: ${feedback.slice(0, 140)}….more`, `You sent the plan back: ${feedback}.less`, `You sent the plan back: ${feedback.slice(0, 140)}….more`]);
});

it("should open a session's log without changing the document", async () => {
  onABoardWith(aPlannedTask());
  await theFake().build("todo-cli", "add-due-dates");
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  await select(user, "Activity");
  const session = activityRows(shownDocument("Activity")).find((row) => row.textContent?.includes("Building agent"));

  await user.click(within(session!).getByRole("button", { name: "Open log" }));

  const log = newestLog((await theFake().task("todo-cli", "add-due-dates")).sessions);
  const dialog = screen.getByRole("dialog", { name: "Agent session" });
  expect([current(), within(dialog).queryByText(log) !== null]).toEqual(["Activity", true]);
});

it("should open the log a note names", async () => {
  onABoardWith(aTaskThatFailedThreeRuns());
  const user = await renderApp();
  await openTask(user, IMPORT);
  await select(user, "Activity");
  const stopped = activityRows(shownDocument("Activity")).find((row) => row.textContent?.includes("Stopped for you"));
  const sentence = stopped?.querySelector(".activity-text")?.textContent;

  await user.click(within(stopped!).getByRole("button", { name: "Open log" }));

  const log = newestLog((await theFake().task("todo-cli", "import-from-csv")).sessions);
  const dialog = screen.getByRole("dialog", { name: "Agent session" });
  expect([sentence, current(), within(dialog).queryByText(log) !== null]).toEqual(["Stopped for you: the agent exited with status 1 without reporting an outcome.", "Activity", true]);
});

it("should show the task loading", () => {
  onABoardWith(aPlannedTask());
  renderInApp(<TaskScreen slug="add-due-dates" projects={[emptyProject()]} project={emptyProject()} onProject={() => {}} />);

  expect(screen.getByText("Loading…")).toBeInTheDocument();
});

it("should fail to show a task the factory cannot read", async () => {
  onABoardWith(aPlannedTask());
  theFake().refuse("task", new Refusal("task 'add-due-dates' has a broken task.toml"));

  renderInApp(<TaskScreen slug="add-due-dates" projects={[emptyProject()]} project={emptyProject()} onProject={() => {}} />);

  expect(await screen.findByText("task 'add-due-dates' has a broken task.toml")).toBeInTheDocument();
});

it("should go back to the board", async () => {
  onABoardWith(aPlannedTask());
  const { asked } = renderInApp(<TaskScreen slug="add-due-dates" projects={[emptyProject()]} project={emptyProject()} onProject={() => {}} />);

  await userEvent.click(await screen.findByRole("button", { name: "‹ Board" }));

  expect(asked.routes).toEqual([{ name: "board" }]);
});

/** A scheduler with nothing queued: yarrtube's idle task shows in its Needs
 * you, not in the queue. */
const EMPTY_QUEUE: SchedulerStatus = { max_agents: 2, running: [], queue: [], usage_limit_resets_at: undefined };
const CODE_KEPT = "The code built so far stays in the worktree. The planner changes the plan from your decision, and the work goes on from that code.";

/** An inline comment done, a bot's comment made a follow-up, and one waiting. */
const REVIEW_COMMENTS: readonly Comment[] = [
  {
    id: "r12",
    kind: "inline",
    author: "alice",
    bot: false,
    path: "src/todo.rs",
    line: 42,
    body: "Call it created_at.",
    created_at: "2026-12-04T10:00:00Z",
    outcome: { kind: "done", note: "renamed" },
  },
  {
    id: "c7",
    kind: "conversation",
    author: "coderabbit",
    bot: true,
    body: "Export as CSV too?",
    created_at: "2026-12-04T10:05:00Z",
    outcome: { kind: "follow-up", note: "split later", follow_up: "export-todos-csv" },
  },
  { id: "c8", kind: "conversation", author: "bob", bot: false, body: "Looks good, one nit.", created_at: "2026-12-04T10:10:00Z" },
];

const REASON = "the plan must answer: The flag is --priority, the plan says --prio";

/** Decides `priority-levels`' findings so that the plan must change: its
 * verification agent sends it back to planning for a plan gap. */
async function sendBackForAPlanGap(): Promise<void> {
  await theFake().answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "plan" }, comment: "" });
}

function aside(): HTMLElement {
  return screen.getByRole("complementary");
}

/** The activity's items in `within`, the latest first, without the attempts of a group. */
function activityRows(within: HTMLElement): HTMLElement[] {
  return Array.from(within.querySelectorAll<HTMLElement>(".activity-day > .activity-list > li"));
}

/** What each item of the activity in `within` says. */
function activityTexts(within: HTMLElement): string[] {
  return activityRows(within).map((row) => row.querySelector(".activity-text")?.textContent ?? "");
}

/** The activity in `within` by day: each heading, and each item's time, who acted and what it says. */
function days(within: HTMLElement): [string, string[][]][] {
  return Array.from(within.querySelectorAll(".activity-day")).map((day) => [
    day.querySelector("h3")?.textContent ?? "",
    Array.from(day.querySelectorAll(":scope > .activity-list > li")).map((row) => [".when", ".actor", ".activity-text"].map((part) => row.querySelector(part)?.textContent ?? "")),
  ]);
}

/** The log of the newest of `sessions`. */
function newestLog(sessions: readonly AgentSession[]): string {
  return sessions[sessions.length - 1]?.log ?? "";
}

function image(name: string): File {
  return new File([new Uint8Array([137, 80, 78, 71])], name, { type: "image/png" });
}

function outcome(): HTMLElement {
  return screen.getByRole("region", { name: "Outcome" });
}

/** A day of December 2026 at `hours`, local time. */
function at(day: number, hours: number, minutes = 0): string {
  return new Date(2026, 11, day, hours, minutes).toISOString();
}

/** A task cancelled from `from` on 6 December at 10:00. */
function aCancelledTask(kept: { kept_branch?: string }, from: "backlog" | "building"): FakeTask {
  return aFakeTask(
    { slug: "pin-todos", description: PINS, phase: "cancelled", updated_at: at(6, 10), ...kept },
    { history: [entry(at(6, 9), "created", "backlog", "backlog"), entry(at(6, 10), "cancelled", from, "cancelled")] },
  );
}

/** A task squashed into main on 7 December at 16:30, its plan read from the archive. */
function aMergedTask(extra: Partial<Omit<FakeTask, "task">> = {}): FakeTask {
  return aFakeTask(
    { slug: "pin-todos", description: PINS, phase: "closed", plan: "openspec/changes/pin-todos", pull_request_url: "https://github.com/sample/todo-cli/pull/31", updated_at: at(7, 16, 30) },
    {
      history: [entry(at(7, 14), "created", "backlog", "backlog"), entry(at(7, 15), "done", "planning", "ready-to-build"), entry(at(7, 16, 30), "merged", "merging", "closed", "squash")],
      sessions: [{ ...aPaidSession("building", 11.45), seconds: 4560 }],
      findings: Array.from({ length: 9 }, (_, index) => ({ id: `F${index + 1}`, status: "fixed", category: "tests", summary: "A finding.", detail: "", risk: "" }) as unknown as Finding),
      plan_files: [{ path: "tasks.md", markdown: "- [x] one\n- [x] two" }],
      plan_source: { folder: "openspec/changes/archive/2026-12-07-pin-todos", branch: "main" },
      pull_request_merged: true,
      ...extra,
    },
  );
}

/** The board on the evening of a day of December 2026. */
function onTheDay(day: number, ...tasks: FakeTask[]): void {
  startNewFake({ projects: [aFakeProject(tasks)], clock: fakeClock(new Date(2026, 11, day, 18, 0)) });
}

function emptyProject(): ProjectBoard {
  return { name: "todo-cli", repository: "~/todo-cli", readiness: READY, tasks: [], error: undefined };
}

function needsYou(): HTMLElement {
  return screen.getByRole("region", { name: "Needs you" });
}

function standing(): HTMLElement {
  return screen.getByRole("region", { name: "Where it stands" });
}

function documents(): HTMLElement {
  return screen.getByRole("navigation", { name: "Documents" });
}

/** What each row of the list "Documents" says. */
function documentRows(): string[] {
  return within(documents())
    .getAllByRole("button")
    .map((row) => row.textContent ?? "");
}

/** The label of the document selected, without its count. */
function current(): string {
  return documents().querySelector('[aria-current="true"] span')?.textContent ?? "";
}

/** Selects a document by its row's name: its label, and its count if it has one. */
async function select(user: UserEvent, name: string | RegExp): Promise<void> {
  const exact = typeof name === "string" ? new RegExp(`^${name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}( [^a-z].*)?$`) : name;
  await user.click(await within(documents()).findByRole("button", { name: exact }));
}

/** The card of the document shown. */
function shownDocument(name: string): HTMLElement {
  return screen.getByRole("article", { name });
}

function onABoardWith(...tasks: FakeTask[]): void {
  startNewFake({ projects: [aFakeProject(tasks)], clock: fakeClock(TEST_NOW) });
}

function aYarrtubeProject(tasks: FakeTask[], overrides: Partial<FakeProject> = {}): FakeProject {
  return aFakeProject(tasks, { name: "yarrtube", repository: "~/dev/personal/yarrtube", ...overrides });
}

/** A task of the backlog, added yesterday. */
function aBacklogTask(): FakeTask {
  return aFakeTask({ slug: "archive-done-todos", description: ARCHIVE, updated_at: ago(24 * 60) }, { history: [entry(ago(24 * 60), "created", "backlog", "backlog")] });
}

/** A task whose planner asked Q1, answered, then Q2 to Q4, open since 12 minutes before `now`. */
function aTaskWithOpenQuestions(now = TEST_NOW): FakeTask {
  return aFakeTask(
    { ...started("config-file-support"), description: CONFIG, phase: "planning", blocked: "the planner has questions", updated_at: ago(12, now) },
    {
      asked: true,
      questions: CONFIG_QUESTIONS,
      plan_files: planOf("config-file-support", "Defaults come from a config file.", [["Config value objects", false]]),
      history: [
        entry(ago(24 * 60, now), "created", "backlog", "backlog"),
        entry(ago(40, now), "started", "backlog", "planning"),
        entry(ago(30, now), "needs-human", "planning", "planning", "the planner has questions"),
        entry(ago(18, now), "answered", "planning", "planning", "Q1"),
        entry(ago(12, now), "needs-human", "planning", "planning", "the planner has questions"),
      ],
    },
  );
}

/** A task planned 25 minutes before `now`, after one question, waiting for its plan to be approved. */
function aPlannedTask(now = TEST_NOW): FakeTask {
  return aFakeTask(
    { ...started("add-due-dates"), number: 3, description: DUE_DATES, phase: "ready-to-build", updated_at: ago(25, now) },
    {
      asked: true,
      plan_files: planOf("add-due-dates", "Todos have no notion of time.", [["DueDate value object", false], ["--due on todo add", false]]),
      history: [
        entry(ago(2 * 24 * 60, now), "created", "backlog", "backlog"),
        entry(ago(60, now), "started", "backlog", "planning"),
        entry(ago(52, now), "needs-human", "planning", "planning", "the planner has questions"),
        entry(ago(49, now), "answered", "planning", "planning", "Q1"),
        entry(ago(25, now), "done", "planning", "ready-to-build", "checks passed"),
      ],
    },
  );
}

/** A task whose building agent has been at work for 14 minutes, two of the plan's five tasks ticked. */
function aTaskBeingBuilt(): FakeTask {
  return aFakeTask(
    { ...started("export-list-as-json"), description: JSON_FLAG, phase: "building", agent_running: true, updated_at: ago(14) },
    {
      asked: true,
      plan_files: planOf("export-list-as-json", "Scripts need the list as JSON.", [
        ["JSON view of a todo", true],
        ["--json on the list command", true],
        ["An empty list is []", false],
        ["Errors as JSON", false],
        ["Help text", false],
      ]),
      history: [entry(ago(24 * 60), "created", "backlog", "backlog"), entry(ago(90), "started", "backlog", "planning"), entry(ago(15), "approved", "ready-to-build", "building")],
      sessions: [unended(ago(88), "planning"), unended(ago(14), "building")],
    },
  );
}

/** A task stopped in building: its lint failed the gate round after round. */
function aTaskStoppedByLint(): FakeTask {
  const stopped = "round cap reached in building; gate failed: lint";
  return aFakeTask(
    { ...started("shell-completions"), description: COMPLETIONS, phase: "building", blocked: stopped, failed_gates: 3, failed_checks: "lint", updated_at: ago(4) },
    {
      asked: true,
      history: [
        entry(ago(2 * 24 * 60), "created", "backlog", "backlog"),
        entry(ago(26 * 60), "approved", "ready-to-build", "building"),
        entry(ago(7), "gate failed", "building", "building", "lint"),
        entry(ago(4), "gate failed", "building", "building", "lint"),
        entry(ago(4), "needs-human", "building", "building", stopped),
      ],
    },
  );
}

/** A task stopped in building after three runs whose agent exited with status 1 a minute in. */
function aTaskThatFailedThreeRuns(): FakeTask {
  const runs = [ago(29), ago(20), ago(11)];
  const logOf = (at: string) => `${at.replace(/[-:]/g, "").slice(0, 15)}Z-building.jsonl`;
  const stalled = (at: string) => `the agent exited with status 1 without reporting an outcome; its log is /home/me/.factory/factory/tasks/import-from-csv/logs/agents/${logOf(at)}`;
  return aFakeTask(
    { ...started("import-from-csv"), description: IMPORT, phase: "building", blocked: "building stopped after 3 failed runs", updated_at: ago(10) },
    {
      asked: true,
      sessions: runs.map((at) => ({ at, phase: "building", log: logOf(at), ended: "the agent exited with status 1", seconds: 60, outcome: undefined, usage: undefined })),
      history: [
        entry(ago(24 * 60), "created", "backlog", "backlog"),
        entry(ago(40), "approved", "ready-to-build", "building"),
        ...runs.flatMap((at) => [
          entry(at, "agent started", "building", "building"),
          entry(new Date(Date.parse(at) + 60_000).toISOString(), "agent stalled", "building", "building", stalled(at)),
        ]),
        entry(ago(10), "needs-human", "building", "building", stalled(runs[2] ?? "")),
      ],
    },
  );
}

/** A task whose verification raised five findings, two of them to decide. */
function aTaskWithFindingsToDecide(): FakeTask {
  return aFakeTask(
    { ...started("priority-levels"), description: PRIORITY, phase: "verification", blocked: "2 findings need a decision", updated_at: ago(9) },
    {
      asked: true,
      audited: true,
      findings: PRIORITY_FINDINGS,
      plan_files: planOf("priority-levels", "Some todos matter more than others.", [["Priority value object", true], ["Sort the list by priority", true]]),
      history: [
        entry(ago(24 * 60), "created", "backlog", "backlog"),
        entry(ago(80), "started", "backlog", "planning"),
        entry(ago(65), "done", "planning", "ready-to-build", "checks passed"),
        entry(ago(55), "approved", "ready-to-build", "building"),
        entry(ago(27), "done", "building", "verification", "checks passed"),
        entry(ago(9), "needs-human", "verification", "verification", "2 findings need a decision"),
      ],
    },
  );
}

/** A task in review whose pull request #14 waits for its checks. */
function aTaskInReview(): FakeTask {
  return aFakeTask(
    {
      ...started("sort-by-created-date"),
      description: SORT,
      phase: "review",
      pull_request_url: "https://github.com/sample/todo-cli/pull/14",
      waiting_for: "checks",
      pull_request_status: { state: "open", review: "none", up_to_date: true, checks: [{ name: "build", result: "passed" }, { name: "test", result: "pending" }] },
      updated_at: ago(60),
    },
    { asked: true, audited: true, history: [entry(ago(2 * 24 * 60), "created", "backlog", "backlog"), entry(ago(60), "done", "publishing", "review", "pull request open")] },
  );
}

/** A task in review whose pull request #48 waits for a person's approval. */
function aPullRequestToApprove(): FakeTask {
  return aFakeTask(
    {
      ...started("todo-templates"),
      description: TEMPLATES,
      phase: "review",
      pull_request_url: "https://github.com/sample/todo-cli/pull/42",
      waiting_for: "approval",
      route: { kind: "human", reasons: ["above your auto-merge level"], set_by_person: false },
      pull_request_status: { state: "open", review: "none", up_to_date: true, checks: [{ name: "build", result: "passed" }] },
      updated_at: ago(75),
    },
    { asked: true, audited: true, history: [entry(ago(2 * 24 * 60), "created", "backlog", "backlog"), entry(ago(75), "done", "publishing", "review", "pull request open")] },
  );
}

/** The project of a task in review whose pull request #48 changes 14 files and has two comments. */
function aProjectWithAPullRequest(): FakeProject {
  const task = aFakeTask(
    {
      ...started("tag-todos"),
      description: TAGS,
      phase: "review",
      pull_request_url: "https://github.com/sample/todo-cli/pull/48",
      waiting_for: "checks",
      pull_request_status: { state: "open", review: "none", up_to_date: true, checks: [{ name: "tests", result: "passed" }, { name: "ci green", result: "failed" }] },
      changes: { files: 14, insertions: 220, deletions: 31 },
      updated_at: ago(35),
    },
    { asked: true, audited: true, history: [entry(ago(2 * 24 * 60), "created", "backlog", "backlog"), entry(ago(35), "done", "publishing", "review", "pull request open")] },
  );
  const at = new Date(0).toISOString();
  return aFakeProject([task], {
    comments: {
      "tag-todos": [
        { id: "C1", kind: "inline", author: "alex", bot: false, path: "src/cli/list.rs", line: 12, body: "Should the tag filter ignore case?", created_at: at },
        { id: "C2", kind: "conversation", author: "ci-bot", bot: true, body: "The job `ci green` failed.", created_at: at },
      ],
    },
  });
}

/** A task of yarrtube in planning whose agent the factory could not run. */
function aTaskThatCouldNotRun(): FakeTask {
  return aFakeTask(
    { ...started("retry-failed-downloads"), description: RETRY, phase: "planning", updated_at: ago(3) },
    {
      history: [entry(ago(5), "created", "backlog", "backlog"), entry(ago(3), "started", "backlog", "planning")],
      run_failures: [{ at: ago(2), phase: "planning", message: "cannot run 'retry-failed-downloads': no playbook declared for planning; set `playbook` under [planning] in the config" }],
    },
  );
}

/** A task merged three days ago, which only the archive lists. */
function anArchivedTask(): FakeTask {
  return anArchivedFakeTask({ slug: "add-done-command", description: "Add a done command.", closed_at: ago(3 * 24 * 60) });
}

/** The worktree, branch and plan folder of a task the factory started. */
function started(slug: string): { slug: string; worktree: string; branch: string; plan: string } {
  return { slug, worktree: `~/.factory/worktrees/${slug}`, branch: slug, plan: `openspec/changes/${slug}` };
}

/** A short plan in `openspec/changes/<slug>`: proposal, design, a task list
 * with the tasks given (ticked when true) and one spec. */
function planOf(slug: string, why: string, tasks: [string, boolean][]): PlanFile[] {
  const folder = `openspec/changes/${slug}`;
  const list = tasks.map(([text, done]) => `- [${done ? "x" : " "}] ${text}`).join("\n");
  return [
    { path: `${folder}/proposal.md`, markdown: `## Why\n\n${why}\n` },
    { path: `${folder}/design.md`, markdown: "## Approach\n\n- Extend the existing module.\n" },
    { path: `${folder}/tasks.md`, markdown: `## Walking skeleton\n\n${list}\n` },
    { path: `${folder}/specs/${slug}/spec.md`, markdown: `## ADDED Requirements\n\n### Requirement: ${why}\n` },
  ];
}

/** A session with nothing recorded of its end. */
function unended(at: string, phase: Phase): AgentSession {
  return { at, phase, log: `logs/${at.replace(/[-:]/g, "").slice(0, 15)}-${phase}.jsonl`, ended: undefined, seconds: undefined, outcome: undefined, usage: undefined };
}

function entry(at: string, event: string, from: Phase, to: Phase, note?: string): HistoryEntry {
  return { at, event, from, to, note };
}

function ago(minutes: number, now = TEST_NOW): string {
  return new Date(now.getTime() - minutes * 60_000).toISOString();
}

const CONFIG_QUESTIONS: Question[] = [
  {
    id: "Q1",
    phase: "planning",
    question: "Where should the file live?",
    context: undefined,
    options: [
      { key: "a", text: "In ~/.config/todo/, following XDG." },
      { key: "b", text: "In ~/.todorc." },
    ],
    recommendation: "a",
    status: "answered",
    answer: "a",
  },
  {
    id: "Q2",
    phase: "planning",
    question: "Which format should the config file use?",
    context: "The repo already depends on a TOML parser for its storage file.",
    options: [
      { key: "a", text: "TOML. No new dependency." },
      { key: "b", text: "YAML. Adds one dependency." },
    ],
    recommendation: "a",
    status: "open",
    answer: undefined,
  },
  {
    id: "Q3",
    phase: "planning",
    question: "What wins when a flag and the config file disagree?",
    context: undefined,
    options: [
      { key: "a", text: "The flag. The config only sets defaults." },
      { key: "b", text: "The config file." },
    ],
    recommendation: "a",
    status: "open",
    answer: undefined,
  },
  {
    id: "Q4",
    phase: "planning",
    question: "Which settings should the first version support?",
    context: undefined,
    options: [],
    recommendation: "Only the default sort order and the storage path.",
    status: "open",
    answer: undefined,
  },
];

const PRIORITY_FINDINGS: Finding[] = [
  { id: "F1", severity: "medium", category: "tests", location: "tests/sort.rs:8", summary: "No test for an empty list", status: "fixed", risk: undefined, recommendation: undefined },
  {
    id: "F2",
    severity: "high",
    category: "correctness",
    location: "src/todo.rs:42",
    summary: "Two todos with the same priority change order between runs",
    status: "needs-decision",
    risk: "Left as it is, the list looks shuffled each time.",
    recommendation: "fix",
  },
  { id: "F3", severity: "low", category: "conventions", location: "src/todo.rs:12", summary: "Public field should be a method", status: "fixed", risk: undefined, recommendation: undefined },
  {
    id: "F4",
    severity: "medium",
    category: "plan",
    location: "src/cli/add.rs:17",
    summary: "The flag is --priority, the plan says --prio",
    status: "needs-decision",
    risk: "The code follows the name the repo uses elsewhere.",
    recommendation: "plan",
  },
  { id: "F5", severity: "low", category: "conventions", location: "src/cli/list.rs:30", summary: "Magic number for column width", status: "left", risk: undefined, recommendation: undefined },
];
