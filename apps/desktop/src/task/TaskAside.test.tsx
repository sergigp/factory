import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, onTestFinished, vi } from "vitest";
import { Refusal, type AgentSession, type Phase, type SessionUsage } from "../api/factory";
import { saveSettings } from "../api/settings";
import { READY, WITHOUT_PLAYBOOKS, boardProject, boardTask, theFake } from "../test-support/fake-board";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { openTask, renderApp } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { activityItems } from "./activity";
import { NeedsYouSection } from "../board/NeedsYouSection";
import { TaskAside } from "./TaskAside";

const DUE_DATES = "Set a due date on a todo and see what is overdue.";
const COMPLETIONS = "Generate shell completions for bash, zsh and fish.";
const ARCHIVE = "Move finished todos out of the main list into an archive file.";
const EDITED_ARCHIVE = "Move finished todos into an archive file, one per month.";
const PRIORITY = "Give each todo a priority and sort by it.";
const SORT = "sort-by-created-date";
const SORT_DESCRIPTION = "A --sort created option on the list command.";
const MIGRATIONS = "touches migrations/0003_due.sql (migrations/**)";

it("should show the task's details and its latest activity", async () => {
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  const task = screen.getByRole("heading", { name: "Task" }).closest("section");
  expect([
    Array.from(task!.querySelectorAll("p")).map((line) => line.textContent),
    activityLines(),
    within(aside()).queryByRole("heading", { name: "History" }),
  ]).toEqual([[DUE_DATES, "add-due-dates"], ["Moved to Ready to build: checks passed.", "You answered: Q1.", "Stopped for you: the planner has questions."], null]);
});

it("should link the pull request in the task details", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const url = "https://github.com/sample/todo-cli/pull/53";
  renderInApp(<TaskAside detail={{ ...detail, task: { ...detail.task, pull_request_url: url } }} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  const task = screen.getByRole("heading", { name: "Task" }).closest("section")!;

  expect(within(task).getByRole("link", { name: "PR #53 ↗" })).toHaveAttribute("href", url);
  expect(task).not.toHaveTextContent(url);
});

it("should show the slug once if the branch is named like it", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");

  renderInApp(<TaskAside detail={{ ...detail, task: { ...detail.task, branch: "add-due-dates" } }} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect(taskLines()[1]).toEqual("add-due-dates");
});

it("should show the branch if it is named otherwise", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");

  renderInApp(<TaskAside detail={{ ...detail, task: { ...detail.task, branch: "feature/due-dates" } }} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect(taskLines()[1]).toEqual("add-due-dates · branch feature/due-dates");
});

it("should date an activity entry from another day", async () => {
  vi.useFakeTimers({ now: new Date(2026, 11, 4, 12, 0), toFake: ["Date"] });
  onTestFinished(() => {
    vi.useRealTimers();
  });
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const yesterday = { at: new Date(2026, 11, 3, 14, 50).toISOString(), event: "approved", from: "ready-to-build" as const, to: "building" as const, note: null };
  const dated = { ...detail, history: [...detail.history.map((entry) => ({ ...entry, at: new Date(2026, 11, 3, 9, 0).toISOString() })), yesterday] };

  renderInApp(<TaskAside detail={dated} readiness={READY} activity={activityItems(dated)} onSeeActivity={() => {}} onDone={() => {}} />);

  expect(within(activitySection()).getAllByRole("listitem")[0]?.firstElementChild?.textContent).toEqual("3 Dec 14:50");
});

it("should show the task's phase and how long it has been in it", async () => {
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  expect(phaseLines()).toEqual(["Ready to build", "In this phase: 25 m"]);
});

it("should count the time in the phase from when the task went back to it", async () => {
  await theFake().feedback("todo-cli", "add-due-dates", "Accept words like tomorrow");
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  expect(phaseLines()).toEqual(["Planning", "In this phase: just now"]);
});

it("should show the phases the task went through, with the pass of a phase it came back to", async () => {
  await theFake().feedback("todo-cli", "add-due-dates", "Accept words like tomorrow");
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  const path = screen.queryByRole("list", { name: "Phase path" });
  expect([
    within(path ?? document.createElement("ol")).queryAllByRole("listitem").map((step) => step.textContent),
    path?.querySelector('[aria-current="step"]')?.textContent,
  ]).toEqual([["Backlog", "Planning", "Ready to build", "Planning · 2nd pass"], "Planning · 2nd pass"]);
});

it("should show no phase path for a task in the backlog", async () => {
  const user = await renderApp();

  await openTask(user, ARCHIVE);

  expect([phaseLines(), screen.queryByRole("list", { name: "Phase path" })]).toEqual([["Backlog", expect.stringMatching(/^In this phase: /)], null]);
});

it("should show the phase of a cancelled task", async () => {
  const user = await renderApp();

  await openTask(user, "Remind me of what is due.");

  expect(await screen.findByRole("region", { name: "Phase" })).toBeInTheDocument();
  expect([phaseLines(), screen.queryByRole("list", { name: "Phases" })]).toEqual([["Cancelled", expect.stringMatching(/^In this phase: /)], null]);
});

it("should show the phase without the time if the history does not say when it entered it", async () => {
  const detail = await theFake().task("yarrtube", "subtitle-language-picker");

  renderInApp(<TaskAside detail={detail} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect(phaseLines()).toEqual(["Publishing"]);
});

it("should approve the plan and go back to the board", async () => {
  const user = await renderApp();
  await openTask(user, DUE_DATES);

  await user.click(screen.getByRole("button", { name: "Approve plan, start building" }));

  expect(await screen.findByText("Plan approved. An agent started building.")).toHaveRole("status");
  expect(screen.getByRole("button", { name: "New task" })).toBeInTheDocument();
  expect((await boardTask("add-due-dates")).phase).toEqual("building");
});

it("should send the plan back with feedback", async () => {
  const user = await renderApp();
  await openTask(user, DUE_DATES);

  expect(screen.getByRole("button", { name: "Send feedback, plan again" })).toBeDisabled();
  await user.type(screen.getByLabelText("Or send it back"), "Accept words like tomorrow");
  await user.click(screen.getByRole("button", { name: "Send feedback, plan again" }));

  expect(await screen.findByText("Feedback sent. The task is back in Planning.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "add-due-dates");
  expect([detail.task.phase, [...detail.history].reverse().find((entry) => entry.event === "feedback")?.note]).toEqual(["planning", "Accept words like tomorrow"]);
});

it("should send feedback with the images picked", async () => {
  const user = await renderApp();
  await openTask(user, DUE_DATES);

  await user.type(screen.getByLabelText("Or send it back"), "Like this mockup");
  await user.upload(within(aside()).getByLabelText("Add images"), image("mockup.png"));
  await user.click(screen.getByRole("button", { name: "Send feedback, plan again" }));

  expect(await screen.findByText("Feedback sent. The task is back in Planning.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "add-due-dates");
  expect([detail.task.phase, detail.attachments.map((attachment) => attachment.name)]).toEqual(["planning", ["01-mockup.png"]]);
});

it("should show the task's images beside it", async () => {
  await theFake().attach("todo-cli", "add-due-dates", image("bug.png"));
  await theFake().attach("todo-cli", "add-due-dates", new File([new Uint8Array([1, 2])], "mockup.jpg", { type: "image/jpeg" }));
  const [withImages, without] = await Promise.all([theFake().task("todo-cli", "add-due-dates"), theFake().task("todo-cli", "archive-done-todos")]);
  const first = renderInApp(<TaskAside detail={withImages} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);
  const images = within(aside()).getByRole("list", { name: "Images" });
  await waitFor(() => expect(within(images).getAllByRole("img").map((shown) => shown.getAttribute("src"))).toEqual([expect.stringMatching(/^blob:/), expect.stringMatching(/^blob:/)]));
  const shown = within(images).getAllByRole("button").map((button) => button.getAttribute("aria-label"));
  first.unmount();

  renderInApp(<TaskAside detail={without} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect([shown, within(aside()).queryByRole("list", { name: "Images" })]).toEqual([["Open 01-bug.png", "Open 02-mockup.jpg"], null]);
});

it("should open an image at full size", async () => {
  await theFake().attach("todo-cli", "add-due-dates", image("bug.png"));
  const user = await renderApp();
  await openTask(user, DUE_DATES);

  await user.click(await within(aside()).findByRole("button", { name: "Open 01-bug.png" }));

  const dialog = screen.getByRole("dialog", { name: "01-bug.png" });
  await waitFor(() => expect(within(dialog).getByRole("img", { name: "01-bug.png" })).toHaveAttribute("src", expect.stringMatching(/^blob:/)));
});

it("should fail to approve the plan if the factory refuses, and stay on the task", async () => {
  theFake().refuse("build", new Refusal("the plan does not validate: openspec validate failed"));
  const user = await renderApp();
  await openTask(user, DUE_DATES);

  await user.click(screen.getByRole("button", { name: "Approve plan, start building" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("the plan does not validate: openspec validate failed");
  expect(screen.getByRole("button", { name: "Approve plan, start building" })).toBeEnabled();
  expect((await boardTask("add-due-dates")).phase).toEqual("ready-to-build");
});

it("should not offer the answer to a blocked task or the decision on a plan gap beside it", async () => {
  await sendBackForAPlanGap();
  const user = await renderApp();
  await openTask(user, COMPLETIONS);
  const blocked = [within(aside()).queryByRole("heading", { name: "Your answer" }), within(aside()).queryByLabelText("Comment for the agent (optional)")];
  await user.click(screen.getByRole("button", { name: "Board" }));

  await openTask(user, PRIORITY);

  expect([...blocked, within(aside()).queryByRole("heading", { name: "Your decision" }), within(aside()).queryByLabelText("Your decision for the planner")]).toEqual([
    null,
    null,
    null,
    null,
  ]);
});

it("should start planning a backlog task", async () => {
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Start planning" }));

  expect(await within(aside()).findByRole("heading", { name: "Agent is planning" })).toBeInTheDocument();
});

it("should edit the description of a backlog task", async () => {
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Edit description" }));
  await user.clear(within(aside()).getByLabelText("Description"));
  await user.type(within(aside()).getByLabelText("Description"), EDITED_ARCHIVE);
  await user.click(within(aside()).getByRole("button", { name: "Save description" }));

  expect(await screen.findByText("Description saved.")).toHaveRole("status");
  await waitFor(() => expect(taskLines()[0]).toEqual(EDITED_ARCHIVE));
  expect(activityLines()[0]).toEqual("You edited the description.");
  expect((await boardTask("archive-done-todos")).description).toEqual(EDITED_ARCHIVE);
});

it("should not save a blank or unchanged description", async () => {
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Edit description" }));
  const untouched = within(aside()).getByRole("button", { name: "Save description" }).hasAttribute("disabled");
  await user.clear(within(aside()).getByLabelText("Description"));

  expect([untouched, within(aside()).getByRole("button", { name: "Save description" }).hasAttribute("disabled")]).toEqual([true, true]);
});

it("should discard the changes", async () => {
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Edit description" }));
  await user.type(within(aside()).getByLabelText("Description"), " And zip it.");
  await user.click(within(aside()).getByRole("button", { name: "Discard changes" }));

  expect(taskLines()[0]).toEqual(ARCHIVE);
  expect(within(aside()).getByRole("button", { name: "Edit description" })).toBeInTheDocument();
  expect((await boardTask("archive-done-todos")).description).toEqual(ARCHIVE);
});

it("should fail to edit if the factory refuses, and keep what was typed", async () => {
  theFake().refuse("edit", new Refusal("cannot edit a task in planning"));
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Edit description" }));
  await user.clear(within(aside()).getByLabelText("Description"));
  await user.type(within(aside()).getByLabelText("Description"), EDITED_ARCHIVE);
  await user.click(within(aside()).getByRole("button", { name: "Save description" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("cannot edit a task in planning");
  expect(within(aside()).getByLabelText("Description")).toHaveValue(EDITED_ARCHIVE);
});

it("should not start planning while the description is being edited", async () => {
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Edit description" }));

  expect(within(aside()).getByRole("button", { name: "Start planning" })).toBeDisabled();
});

it("should close the edit of the description if the task leaves the backlog", async () => {
  const user = await renderApp();
  await openTask(user, ARCHIVE);
  await user.click(within(aside()).getByRole("button", { name: "Edit description" }));
  await user.type(within(aside()).getByLabelText("Description"), " And zip it.");

  await theFake().plan("todo-cli", "archive-done-todos");

  await waitFor(() => expect(within(aside()).queryByRole("button", { name: "Save description" })).not.toBeInTheDocument());
  expect(taskLines()[0]).toEqual(ARCHIVE);
});

it("should not offer to edit a task past the backlog", async () => {
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  expect(within(aside()).queryByRole("button", { name: "Edit description" })).not.toBeInTheDocument();
});

it("should disable Start planning and list the missing items while the project is not ready", async () => {
  theFake().setReadiness("todo-cli", WITHOUT_PLAYBOOKS);
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  const start = within(aside()).getByRole("button", { name: "Start planning" });
  const move = start.closest("section")!;
  expect([start.hasAttribute("disabled"), within(move).queryAllByRole("listitem").map((item) => item.textContent)]).toEqual([
    true,
    WITHOUT_PLAYBOOKS.missing,
  ]);
});

it("should start the agent of a task no agent runs", async () => {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "1 waiting in yarrtube" }));
  await openTask(user, "Retry a failed download three times before giving up.");

  expect(within(aside()).getByRole("heading", { name: "No agent is running" })).toBeInTheDocument();
  await user.click(within(aside()).getByRole("button", { name: "Start agent" }));

  expect(await within(aside()).findByRole("heading", { name: "Agent is planning" })).toBeInTheDocument();
});

it("should say beside a queued or paused task what it waits for, with no Start agent", async () => {
  const detail = await theFake().task("todo-cli", "export-list-as-json");
  const idle = { ...detail, task: { ...detail.task, agent_running: false, waits_on: "agent" as const } };
  const entry = { project: "todo-cli", task: "export-list-as-json", problem: null, usage_limit_resets_at: null };
  const first = renderInApp(<TaskAside detail={idle} readiness={READY} queued={{ ...entry, waiting_since: "2026-12-04T10:00:00Z", paused: false, place: 2, of: 3 }} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);
  const queued = moveLines();
  first.unmount();

  renderInApp(<TaskAside detail={idle} readiness={READY} queued={{ ...entry, waiting_since: "2026-12-04T10:00:00Z", paused: true, place: 1, of: 1 }} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect([queued, moveLines(), screen.queryByRole("button", { name: "Start agent" })]).toEqual([
    ["Waiting for an agent", "2 of 3 in the queue. An agent starts on it when one is free."],
    ["Waiting for the scheduler", "The scheduler is paused: no agent starts until it resumes."],
    null,
  ]);
});

it("should say a task waits for the usage limit beside the task", async () => {
  const detail = await theFake().task("todo-cli", "export-list-as-json");
  const idle = { ...detail, task: { ...detail.task, agent_running: false, waits_on: "agent" as const } };
  const resetsAt = new Date(new Date().getFullYear(), new Date().getMonth(), new Date().getDate(), 19, 30).toISOString();
  const queued = { project: "todo-cli", task: "export-list-as-json", waiting_since: "2026-12-04T10:00:00Z", problem: null, paused: false, place: 1, of: 1, usage_limit_resets_at: resetsAt };

  renderInApp(<TaskAside detail={idle} readiness={READY} queued={queued} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect(moveLines()).toEqual(["Waiting for the usage limit", "No agent starts until the Claude usage limit resets at 19:30."]);
});

it("should say an agent is at work beside the task", async () => {
  const detail = await theFake().task("todo-cli", "export-list-as-json");

  renderInApp(<TaskAside detail={detail} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect(moveLines()).toEqual(["Agent is building", "This page updates when the agent is done."]);
});

it("should show the missing items beside a task of a project that is not ready", async () => {
  theFake().setReadiness("yarrtube", WITHOUT_PLAYBOOKS);
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "1 waiting in yarrtube" }));

  await openTask(user, "Retry a failed download three times before giving up.");

  const move = within(aside()).getByRole("heading", { name: "The project is not ready" }).closest("section")!;
  expect([within(move).getAllByRole("listitem").map((item) => item.textContent), within(aside()).queryByRole("button", { name: "Start agent" })]).toEqual([
    WITHOUT_PLAYBOOKS.missing,
    null,
  ]);
});

it("should show the problem beside an idle task", async () => {
  theFake().setProblem("yarrtube", "retry-failed-downloads", "task 'retry-failed-downloads' has no worktree to work in");
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "1 waiting in yarrtube" }));

  await openTask(user, "Retry a failed download three times before giving up.");

  const move = within(aside()).getByRole("heading", { name: "No agent is running" }).closest("section")!;
  expect(Array.from(move.children).map((line) => line.textContent)).toEqual([
    "No agent is running",
    "task 'retry-failed-downloads' has no worktree to work in",
    "Start agent",
  ]);
});

it("should show the route with its reasons and complexity", async () => {
  theFake().setTask("todo-cli", SORT, { route: { kind: "human", reasons: [MIGRATIONS], set_by_person: false }, complexity: "medium" });
  const routed = renderInApp(<TaskAside detail={await theFake().task("todo-cli", SORT)} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);
  const lines = routeLines();
  routed.unmount();

  renderInApp(<TaskAside detail={await theFake().task("todo-cli", "export-list-as-json")} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect([lines, screen.queryByRole("region", { name: "Route" })]).toEqual([["Route", "Needs a person", MIGRATIONS, "Complexity: medium", "Can merge alone"], null]);
});

it("should force a person on an auto route", async () => {
  theFake().setTask("todo-cli", SORT, { route: { kind: "auto", reasons: [], set_by_person: false } });
  const setRoute = vi.spyOn(theFake(), "setRoute");
  onTestFinished(() => setRoute.mockRestore());
  const user = await renderApp();
  await openTask(user, SORT_DESCRIPTION);

  await user.click(within(route()).getByRole("button", { name: "Needs a person" }));

  await waitFor(() => expect(routeLines()[1]).toEqual("Needs a person (set by you)"));
  expect(setRoute.mock.calls).toEqual([["todo-cli", SORT, "human"]]);
});

it("should show a refused auto route as a notice", async () => {
  const refusal = `the route stays human: ${MIGRATIONS}`;
  theFake().setTask("todo-cli", SORT, { route: { kind: "human", reasons: [MIGRATIONS], set_by_person: false } });
  theFake().refuse("setRoute", new Refusal(refusal, "human-route-required"));
  const { asked } = renderInApp(<TaskAside detail={await theFake().task("todo-cli", SORT)} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  await userEvent.click(within(route()).getByRole("button", { name: "Can merge alone" }));

  await waitFor(() => expect(asked.notices).toEqual([refusal]));
  expect([asked.refusals, within(route()).getByRole("button", { name: "Can merge alone" })]).toEqual([[], expect.anything()]);
});

it("should approve a pull request waiting for approval", async () => {
  theFake().setTask("todo-cli", SORT, { waits_on: "human", waiting_for: "approval" });
  const approve = vi.spyOn(theFake(), "approve");
  onTestFinished(() => approve.mockRestore());
  const user = await renderApp();
  await openTask(user, SORT_DESCRIPTION);
  const lines = moveLines();

  await user.click(within(aside()).getByRole("button", { name: "Approve" }));

  await waitFor(() => expect(moveLines()[0]).toEqual("In review"));
  expect(approve.mock.calls).toEqual([["todo-cli", SORT]]);
  expect(lines).toEqual(["Your move", "The pull request is green and needs a person's approval.", "Approve", "Open pull request"]);
});

it("should show approved on the task screen a task approved on the board", async () => {
  theFake().setTask("todo-cli", SORT, { waits_on: "human", waiting_for: "approval" });
  const detail = await theFake().task("todo-cli", SORT);
  renderInApp(
    <>
      <NeedsYouSection tasks={[detail.task]} readiness={READY} elsewhere={[]} onProject={() => undefined} />
      <TaskAside detail={detail} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />
    </>,
  );

  await userEvent.click(screen.getByRole("button", { name: "Approve and merge" }));

  expect(await within(aside()).findByRole("button", { name: "Approved, merging soon" })).toBeDisabled();
});

it("should check a task in review now", async () => {
  theFake().setTask("todo-cli", SORT, { waits_on: "pull-request", waiting_for: "checks" });
  const run = vi.spyOn(theFake(), "run");
  onTestFinished(() => run.mockRestore());
  renderInApp(<TaskAside detail={await theFake().task("todo-cli", SORT)} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);
  const lines = moveLines();

  await userEvent.click(within(aside()).getByRole("button", { name: "Check now" }));

  await waitFor(() => expect(run.mock.calls).toEqual([["todo-cli", SORT]]));
  expect([lines, document.querySelector(".split-aside .move")?.className]).toEqual([
    ["In review", "In review: waiting for CI", "Open pull request", "Check now"],
    "move move-neutral",
  ]);
});

it("should close a task blocked in merging if merged", async () => {
  theFake().setTask("yarrtube", "cache-channel-thumbnails", { phase: "merging", blocked: "merge failed: Head branch was modified", waits_on: "human" });
  const { asked } = renderInApp(
    <TaskAside detail={await theFake().task("yarrtube", "cache-channel-thumbnails")} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />,
    "yarrtube",
  );
  const lines = moveLines();

  await userEvent.click(within(aside()).getByRole("button", { name: "Close if merged" }));

  await waitFor(() => expect(asked.notices).toEqual(["Pull request merged. Task closed."]));
  expect([lines, (await boardTask("cache-channel-thumbnails", "yarrtube")).phase]).toEqual([
    ["Your move", "merge failed: Head branch was modified", "Open pull request", "Close if merged"],
    "closed",
  ]);
});

it("should open the worktree in VS Code", async () => {
  const window = fakeDesktopWindow();
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.click(screen.getByRole("button", { name: "Open worktree in VS Code" }));

  await waitFor(() => expect(window.opened).toEqual(["vscode://file/~/.factory/worktrees/shell-completions"]));
});

it("should open the worktree over SSH if the server's host is set", async () => {
  saveSettings({ serverAddress: null, sshHost: "lab" });
  const window = fakeDesktopWindow();
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.click(screen.getByRole("button", { name: "Open worktree in VS Code" }));

  await waitFor(() => expect(window.opened).toEqual(["vscode://vscode-remote/ssh-remote+lab/~/.factory/worktrees/shell-completions"]));
});

it("should say if the system fails to open the worktree", async () => {
  fakeDesktopWindow(new Error("no application handles vscode: links"));
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.click(screen.getByRole("button", { name: "Open worktree in VS Code" }));

  expect(await screen.findByText("no application handles vscode: links")).toHaveRole("status");
});

it("should offer to cancel a task in progress, not to remove it", async () => {
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.click(within(aside()).getByRole("button", { name: "Cancel task" }));

  expect(within(aside()).queryByRole("button", { name: "Remove record" })).not.toBeInTheDocument();
  expect(screen.getByRole("dialog", { name: "Cancel this task?" })).toBeInTheDocument();
});

it("should remove the record of a backlog task and go back to the board", async () => {
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Remove record" }));

  expect(await screen.findByRole("button", { name: "New task" })).toBeInTheDocument();
  await waitFor(() => expect(screen.queryByRole("button", { name: ARCHIVE })).not.toBeInTheDocument());
  expect((await boardProject("todo-cli")).tasks.map((task) => task.slug)).not.toContain("archive-done-todos");
});

it("should fail to remove a record if the factory refuses, and stay on the task", async () => {
  theFake().refuse("remove", new Refusal("the task is locked by another command"));
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Remove record" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("the task is locked by another command");
  expect(screen.getByRole("heading", { name: "Activity" })).toBeInTheDocument();
});

it("should offer only to remove the record of a closed task", async () => {
  const user = await renderApp();

  await openTask(user, "Pin a todo to the top of the list.");

  expect(within(aside()).getAllByRole("button").map((button) => button.textContent)).toEqual(["See all activity", "Remove record"]);
  expect(activityLines()).toEqual(["You closed the task."]);
});

it("should show an archived task without any move", async () => {
  const detail = await theFake().task("todo-cli", "add-done-command");
  const human = { kind: "human" as const, reasons: ["touches migrations"], set_by_person: false };
  const archived = { ...detail, task: { ...detail.task, archived: true, route: human, pull_request_url: "https://github.com/sample/todo-cli/pull/9" } };

  renderInApp(<TaskAside detail={archived} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect(within(aside()).queryAllByRole("button")).toEqual([]);
  expect(within(route()).getByText("Needs a person")).toBeInTheDocument();
  expect(within(aside()).getByRole("link", { name: "PR #9 ↗" })).toBeInTheDocument();
});

it("should still offer remove record on a task closed today", async () => {
  const detail = await theFake().task("todo-cli", "pin-todos");

  renderInApp(<TaskAside detail={detail} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect(within(aside()).getByRole("button", { name: "Remove record" })).toBeInTheDocument();
});

it("should copy a cancelled task into a new task with its images", async () => {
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
  await theFake().attach("todo-cli", "archive-done-todos", image("one.png"));
  await theFake().attach("todo-cli", "archive-done-todos", image("two.png"));
  await theFake().cancel("todo-cli", "archive-done-todos", false);
  const read = theFake().attachment.bind(theFake());
  onTestFinished(() => {
    vi.restoreAllMocks();
  });
  vi.spyOn(theFake(), "attachment").mockImplementation((project, slug, name) => (name.includes("one") ? Promise.reject(new Refusal("gone")) : read(project, slug, name)));
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Copy into a new task" }));

  const dialog = await screen.findByRole("dialog", { name: "New task" });
  expect(within(dialog).getByText("Not every image could be copied.")).toBeInTheDocument();
  expect(within(dialog).queryByRole("button", { name: "Remove one.png" })).toBeNull();
  expect(within(dialog).getByRole("button", { name: "Remove two.png" })).toBeInTheDocument();
});

it("should not offer copy on a task that is not cancelled", async () => {
  const user = await renderApp();

  await openTask(user, "Pin a todo to the top of the list.");

  expect(within(aside()).queryByRole("button", { name: "Copy into a new task" })).toBeNull();
});

it("should show the usage of each phase above the activity, with a total", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const sessions = [session("planning", 300, 1.5), session("building", 3900, 7.4), session("planning", 420, 2.73)];
  const withSessions = { ...detail, sessions };

  renderInApp(<TaskAside detail={withSessions} readiness={READY} activity={activityItems(withSessions)} onSeeActivity={() => {}} onDone={() => {}} />);

  expect([usageRows(), headings().slice(-2)]).toEqual([
    ["Planning · 12 m · $4.23", "Building · 1 h 5 m · $7.40", "Total · 1 h 17 m · $11.63"],
    ["Usage", "Activity"],
  ]);
});

it("should say the tokens of a phase in thousands and millions", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const sessions = [
    session("planning", 300, 1.5, { output_tokens: 512, cache_write_tokens: 1_250_000 }),
    session("building", 600, 2, { output_tokens: 60_000, cache_write_tokens: 224_000 }),
    session("building", 60, 0.5, { output_tokens: 323, cache_write_tokens: 848 }),
  ];

  renderInApp(<TaskAside detail={{ ...detail, sessions }} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect(usageTokens()).toEqual(["512 output · 1.3M cache write", "60.3k output · 224.8k cache write", "60.8k output · 1.5M cache write"]);
});

it("should mark the cost of a phase with a run without a cost yet", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const killed: AgentSession = { ...session("building", 10, 0), ended: "the agent was killed", outcome: null, usage: null };
  const sessions = [session("planning", 300, 1.5), session("building", 3900, 7.4), killed];

  renderInApp(<TaskAside detail={{ ...detail, sessions }} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect(usageCosts()).toEqual([
    ["$1.50", null],
    ["$7.40+", "1 run without a cost yet"],
    ["$8.90+", "1 run without a cost yet"],
  ]);
});

it("should count an agent at work as a run without a cost yet", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const atWork: AgentSession = { ...session("verification", null, 0), ended: null, outcome: null, usage: null };

  renderInApp(<TaskAside detail={{ ...detail, sessions: [atWork] }} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect(usageCosts()).toEqual([
    ["$0.00+", "1 run without a cost yet"],
    ["$0.00+", "1 run without a cost yet"],
  ]);
});

it("should leave a session without a duration out of the run time", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const sessions = [session("planning", 300, 1.5), session("planning", null, 0.5)];

  renderInApp(<TaskAside detail={{ ...detail, sessions }} readiness={READY} activity={[]} onSeeActivity={() => {}} onDone={() => {}} />);

  expect(usageRows()).toEqual(["Planning · 5 m · $2.00", "Total · 5 m · $2.00"]);
});

it("should hide the usage of a task without sessions", async () => {
  const user = await renderApp();

  await openTask(user, ARCHIVE);

  expect(headings()).toEqual(["Your move", "Task", "Activity"]);
});

/** A session of `phase` that ran `seconds` and cost `costUsd`. */
function session(phase: Phase, seconds: number | null, costUsd: number, tokens: Partial<SessionUsage> = {}): AgentSession {
  return {
    at: "2026-12-01T10:00:00+00:00",
    phase,
    log: `logs/${phase}-${seconds}-${costUsd}.jsonl`,
    ended: "the agent ended",
    seconds,
    outcome: "done",
    usage: { cost_usd: costUsd, output_tokens: 0, cache_write_tokens: 0, ...tokens },
  };
}

/** The first line of each row of the side's "Usage" section. */
function usageRows(): string[] {
  return Array.from(document.querySelectorAll(".usage .usage-head")).map((row) => row.textContent ?? "");
}

/** The tokens line of each row of the side's "Usage" section. */
function usageTokens(): string[] {
  return Array.from(document.querySelectorAll(".usage .usage-tokens")).map((row) => row.textContent ?? "");
}

/** The cost of each row of the side's "Usage" section, with its title. */
function usageCosts(): [string, string | null][] {
  return Array.from(document.querySelectorAll(".usage .usage-cost")).map((cost) => [cost.textContent ?? "", cost.getAttribute("title")]);
}

/** The side's section headings, in order. */
function headings(): string[] {
  return within(aside()).getAllByRole("heading").map((heading) => heading.textContent ?? "");
}

function image(name: string): File {
  return new File([new Uint8Array([137, 80, 78, 71])], name, { type: "image/png" });
}

/** Decides `priority-levels`' findings so that the plan must change: its
 * verification agent sends it back to planning for a plan gap. */
async function sendBackForAPlanGap(): Promise<void> {
  await theFake().answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "plan" }, comment: "" });
}

/** What the move section of the side says, line by line. */
function moveLines(): string[] {
  const move = document.querySelector(".split-aside .move");
  return Array.from(move?.children ?? []).map((line) => line.textContent ?? "");
}

/** What the side's "Task" section says, paragraph by paragraph. */
function taskLines(): string[] {
  const task = screen.getByRole("heading", { name: "Task" }).closest("section");
  return Array.from(task?.querySelectorAll("p") ?? []).map((line) => line.textContent ?? "");
}

/** What the side's "Phase" section says, line by line, without its phase path. */
function phaseLines(): string[] {
  return Array.from(screen.getByRole("region", { name: "Phase" }).children)
    .filter((line) => line.getAttribute("aria-label") !== "Phase path")
    .map((line) => line.textContent ?? "");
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
