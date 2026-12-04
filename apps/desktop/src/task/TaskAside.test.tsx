import { screen, waitFor, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { expect, it, onTestFinished, vi } from "vitest";
import { Refusal, type AgentSession, type Phase, type SessionUsage } from "../api/factory";
import { saveSettings } from "../api/settings";
import { READY, WITHOUT_PLAYBOOKS, boardProject, boardTask, theFake } from "../test-support/fake-board";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { openTask, renderApp } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { TaskAside } from "./TaskAside";

const DUE_DATES = "Set a due date on a todo and see what is overdue.";
const COMPLETIONS = "Generate shell completions for bash, zsh and fish.";
const ARCHIVE = "Move finished todos out of the main list into an archive file.";
const EDITED_ARCHIVE = "Move finished todos into an archive file, one per month.";
const PRIORITY = "Give each todo a priority and sort by it.";

it("should show the task's details and its history, the latest first", async () => {
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  const task = screen.getByRole("heading", { name: "Task" }).closest("section");
  expect(Array.from(task!.querySelectorAll("p")).map((line) => line.textContent)).toEqual([DUE_DATES, "add-due-dates"]);
  expect(within(history()).getAllByRole("listitem").map((entry) => entry.lastElementChild?.textContent)).toEqual([
    "Moved to Ready to build: checks passed.",
    "You answered: Q1.",
    "Stopped for you: the planner has questions.",
    "You started planning.",
    "Task added to the backlog.",
  ]);
});

it("should show the slug once if the branch is named like it", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");

  renderInApp(<TaskAside detail={{ ...detail, task: { ...detail.task, branch: "add-due-dates" } }} readiness={READY} onDone={() => {}} />);

  expect(taskLines()[1]).toEqual("add-due-dates");
});

it("should show the branch if it is named otherwise", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");

  renderInApp(<TaskAside detail={{ ...detail, task: { ...detail.task, branch: "feature/due-dates" } }} readiness={READY} onDone={() => {}} />);

  expect(taskLines()[1]).toEqual("add-due-dates · branch feature/due-dates");
});

it("should open the log of a history entry", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const stalled = {
    at: new Date().toISOString(),
    event: "agent stalled",
    from: "building" as const,
    to: "building" as const,
    note: "the agent exited with status 1 without reporting an outcome; its log is /home/me/.factory/factory/tasks/add-due-dates/logs/agents/20261204T145054Z-building.jsonl",
  };
  const { asked } = renderInApp(<TaskAside detail={{ ...detail, history: [...detail.history, stalled] }} readiness={READY} onDone={() => {}} />);
  const entry = within(history()).getAllByRole("listitem")[0]!;

  await userEvent.click(within(entry).getByRole("button", { name: "Open log" }));

  expect([entry.lastElementChild?.textContent, asked.dialogs]).toEqual([
    "The agent ended with nothing to act on: the agent exited with status 1 without reporting an outcome. Open log",
    [{ name: "log", slug: "add-due-dates", log: "20261204T145054Z-building.jsonl" }],
  ]);
});

it("should show the transcript of the log a history entry names", async () => {
  const user = await renderApp();
  await openTask(user, COMPLETIONS);
  const stalled = within(history())
    .getAllByRole("listitem")
    .find((entry) => within(entry).queryByRole("button", { name: "Open log" }))!;

  await user.click(within(stalled).getByRole("button", { name: "Open log" }));

  const dialog = screen.getByRole("dialog", { name: "Agent session" });
  expect(await within(dialog).findByText("1m 15s · 3 turns · $0.42")).toBeInTheDocument();
});

it("should date a history entry from another day", async () => {
  vi.useFakeTimers({ now: new Date(2026, 11, 4, 12, 0), toFake: ["Date"] });
  onTestFinished(() => {
    vi.useRealTimers();
  });
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const yesterday = { at: new Date(2026, 11, 3, 14, 50).toISOString(), event: "approved", from: "ready-to-build" as const, to: "building" as const, note: null };

  renderInApp(<TaskAside detail={{ ...detail, history: [...detail.history, yesterday] }} readiness={READY} onDone={() => {}} />);

  expect(within(history()).getAllByRole("listitem")[0]?.firstElementChild?.textContent).toEqual("3 Dec 14:50");
});

it("should show the task's phase and how long it has been in it", async () => {
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  expect(phaseLines()).toEqual(["Ready to build", "In this phase: 25m"]);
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

  await openTask(user, "Sync todos with a remote server.");

  expect(await screen.findByRole("region", { name: "Phase" })).toBeInTheDocument();
  expect([phaseLines(), screen.queryByRole("list", { name: "Phases" })]).toEqual([["Cancelled", "In this phase: 4d"], null]);
});

it("should show the phase without the time if the history does not say when it entered it", async () => {
  const detail = await theFake().task("yarrtube", "subtitle-language-picker");

  renderInApp(<TaskAside detail={detail} readiness={READY} onDone={() => {}} />);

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

it("should answer a blocked task with the images picked", async () => {
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.upload(within(aside()).getByLabelText("Add images"), image("error.png"));
  await user.click(screen.getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByText("Answer sent. An agent resumed building.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "shell-completions");
  expect([detail.task.blocked, detail.attachments.map((attachment) => attachment.name)]).toEqual([null, ["01-error.png"]]);
});

it("should keep the comment and the images if an image is refused", async () => {
  theFake().refuse("attach", new Refusal("cannot attach images to a task in building"));
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.type(screen.getByLabelText("Comment for the agent (optional)"), "See the error");
  await user.upload(within(aside()).getByLabelText("Add images"), image("error.png"));
  await user.click(screen.getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("cannot attach images to a task in building");
  expect([
    screen.getByLabelText("Comment for the agent (optional)"),
    within(aside()).getAllByRole("img").map((thumbnail) => thumbnail.getAttribute("alt")),
    (await boardTask("shell-completions")).blocked,
  ]).toEqual([expect.objectContaining({ value: "See the error" }), ["error.png"], expect.any(String)]);
});

it("should show the task's images beside it", async () => {
  await theFake().attach("todo-cli", "add-due-dates", image("bug.png"));
  await theFake().attach("todo-cli", "add-due-dates", new File([new Uint8Array([1, 2])], "mockup.jpg", { type: "image/jpeg" }));
  const [withImages, without] = await Promise.all([theFake().task("todo-cli", "add-due-dates"), theFake().task("todo-cli", "archive-done-todos")]);
  const first = renderInApp(<TaskAside detail={withImages} readiness={READY} onDone={() => {}} />);
  const images = within(aside()).getByRole("list", { name: "Images" });
  await waitFor(() => expect(within(images).getAllByRole("img").map((shown) => shown.getAttribute("src"))).toEqual([expect.stringMatching(/^blob:/), expect.stringMatching(/^blob:/)]));
  const shown = within(images).getAllByRole("button").map((button) => button.getAttribute("aria-label"));
  first.unmount();

  renderInApp(<TaskAside detail={without} readiness={READY} onDone={() => {}} />);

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

it("should answer a blocked task with a comment and resume its phase", async () => {
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.type(screen.getByLabelText("Comment for the agent (optional)"), "Remove the unused import");
  await user.click(screen.getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByText("Answer sent. An agent resumed building.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "shell-completions");
  expect([detail.task.blocked, detail.task.failed_gates, detail.task.agent_running, [...detail.history].reverse().find((entry) => entry.event === "answered")?.note]).toEqual([
    null,
    0,
    true,
    "Remove the unused import",
  ]);
});

it("should fail to answer a blocked task if the factory refuses", async () => {
  theFake().refuse("answer", new Refusal("task is not blocked"));
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.click(screen.getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("task is not blocked");
  expect(screen.getByRole("button", { name: "Answer and resume building" })).toBeEnabled();
});

it("should send the decision on a plan gap to the planner", async () => {
  await sendBackForAPlanGap();
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await user.type(screen.getByLabelText("Your decision for the planner"), "Keep --priority, the name the repo uses");
  await user.click(screen.getByRole("button", { name: "Send decision, plan again" }));

  expect(await screen.findByText("Decision sent. An agent resumed planning.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "priority-levels");
  const answered = [...detail.history].reverse().find((entry) => entry.event === "answered");
  expect([detail.task.phase, detail.task.blocked, answered?.note]).toEqual(["planning", null, "Keep --priority, the name the repo uses"]);
});

it("should fail to send a decision on a plan gap if none is written", async () => {
  await sendBackForAPlanGap();
  const user = await renderApp();
  await openTask(user, PRIORITY);
  const send = screen.getByRole("button", { name: "Send decision, plan again" });
  const empty = send.hasAttribute("disabled");

  await user.type(screen.getByLabelText("Your decision for the planner"), "   ");
  await user.click(send);

  expect([empty, send.hasAttribute("disabled"), (await boardTask("priority-levels")).blocked]).toEqual([
    true,
    true,
    "plan gap: the plan must answer: The flag is --priority, the plan says --prio",
  ]);
});

it("should show the reason of a plan gap once in the history", async () => {
  await sendBackForAPlanGap();
  const user = await renderApp();

  await openTask(user, PRIORITY);

  expect(historyLines().slice(0, 2)).toEqual([
    "Back to Planning for a gap in the plan.",
    "The agent found a gap in the plan: the plan must answer: The flag is --priority, the plan says --prio.",
  ]);
});

it("should cut a long note in the history behind more", async () => {
  const feedback = "Accept relative dates. ".repeat(14).slice(0, 300);
  await theFake().feedback("todo-cli", "add-due-dates", feedback);
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  const feedbackLine = () => historyLines().find((line) => line.startsWith("You sent the plan back"));
  const seen = [feedbackLine()];

  await clickInEntry(user, "You sent the plan back", "more");
  seen.push(feedbackLine());
  await clickInEntry(user, "You sent the plan back", "less");
  seen.push(feedbackLine());

  expect(seen).toEqual([
    `You sent the plan back: ${feedback.slice(0, 140)}…. more`,
    `You sent the plan back: ${feedback}. less`,
    `You sent the plan back: ${feedback.slice(0, 140)}…. more`,
  ]);
});

it("should open the log of the session an agent started from the history", async () => {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "1 waiting in yarrtube" }));
  await openTask(user, "Retry a failed download three times before giving up.");
  await user.click(within(aside()).getByRole("button", { name: "Start agent" }));
  await screen.findByRole("heading", { level: 1, name: "Agent is planning" });

  await clickInEntry(user, "An agent started planning.", "Open log");

  const [session] = (await theFake().task("yarrtube", "retry-failed-downloads")).sessions;
  const dialog = screen.queryByRole("dialog", { name: "Agent session" });
  expect([historyLines()[0], dialog !== null && within(dialog).queryByText(session?.log ?? "") !== null]).toEqual([
    "An agent started planning. Open log",
    true,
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
  expect(within(history()).getAllByRole("listitem")[0]?.lastElementChild?.textContent).toEqual("You edited the description.");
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
  const first = renderInApp(<TaskAside detail={idle} readiness={READY} queued={{ ...entry, paused: false, place: 2, of: 3 }} onDone={() => {}} />);
  const queued = moveLines();
  first.unmount();

  renderInApp(<TaskAside detail={idle} readiness={READY} queued={{ ...entry, paused: true, place: 1, of: 1 }} onDone={() => {}} />);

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
  const queued = { project: "todo-cli", task: "export-list-as-json", problem: null, paused: false, place: 1, of: 1, usage_limit_resets_at: resetsAt };

  renderInApp(<TaskAside detail={idle} readiness={READY} queued={queued} onDone={() => {}} />);

  expect(moveLines()).toEqual(["Waiting for the usage limit", "No agent starts until the Claude usage limit resets at 19:30."]);
});

it("should say an agent is at work beside the task", async () => {
  const detail = await theFake().task("todo-cli", "export-list-as-json");

  renderInApp(<TaskAside detail={detail} readiness={READY} onDone={() => {}} />);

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

it("should offer the pull request of a published task", async () => {
  const user = await renderApp();

  await openTask(user, "A --sort created option on the list command.");

  expect(aside()).toHaveTextContent("Review and merge the pull request on GitHub, then close the task.");
  expect(aside()).toHaveTextContent("https://github.com/sample/todo-cli/pull/14");
  expect(within(aside()).getByRole("button", { name: "Open pull request" })).toBeInTheDocument();
  expect(within(aside()).getByRole("button", { name: "Close if merged" })).toBeInTheDocument();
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
  expect(screen.getByRole("heading", { name: "History" })).toBeInTheDocument();
});

it("should offer only to remove the record of a closed task", async () => {
  const user = await renderApp();

  await openTask(user, "Add a done command.");

  expect(within(aside()).getAllByRole("button").map((button) => button.textContent)).toEqual(["Remove record"]);
  expect(within(history()).getByText("You closed the task.")).toBeInTheDocument();
});

it("should show the usage of each phase above the history, with a total", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const sessions = [session("planning", 300, 1.5), session("building", 3900, 7.4), session("planning", 420, 2.73)];

  renderInApp(<TaskAside detail={{ ...detail, sessions }} readiness={READY} onDone={() => {}} />);

  expect([usageRows(), headings().slice(-2)]).toEqual([
    ["Planning · 12 min · $4.23", "Building · 1 h 05 min · $7.40", "Total · 1 h 17 min · $11.63"],
    ["Usage", "History"],
  ]);
});

it("should say the tokens of a phase in thousands and millions", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const sessions = [
    session("planning", 300, 1.5, { output_tokens: 512, cache_write_tokens: 1_250_000 }),
    session("building", 600, 2, { output_tokens: 60_000, cache_write_tokens: 224_000 }),
    session("building", 60, 0.5, { output_tokens: 323, cache_write_tokens: 848 }),
  ];

  renderInApp(<TaskAside detail={{ ...detail, sessions }} readiness={READY} onDone={() => {}} />);

  expect(usageTokens()).toEqual(["512 output · 1.3M cache write", "60.3k output · 224.8k cache write", "60.8k output · 1.5M cache write"]);
});

it("should mark the cost of a phase with a run without a cost yet", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const killed: AgentSession = { ...session("building", 10, 0), ended: "the agent was killed", outcome: null, usage: null };
  const sessions = [session("planning", 300, 1.5), session("building", 3900, 7.4), killed];

  renderInApp(<TaskAside detail={{ ...detail, sessions }} readiness={READY} onDone={() => {}} />);

  expect(usageCosts()).toEqual([
    ["$1.50", null],
    ["$7.40+", "1 run without a cost yet"],
    ["$8.90+", "1 run without a cost yet"],
  ]);
});

it("should count an agent at work as a run without a cost yet", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const atWork: AgentSession = { ...session("verification", null, 0), ended: null, outcome: null, usage: null };

  renderInApp(<TaskAside detail={{ ...detail, sessions: [atWork] }} readiness={READY} onDone={() => {}} />);

  expect(usageCosts()).toEqual([
    ["$0.00+", "1 run without a cost yet"],
    ["$0.00+", "1 run without a cost yet"],
  ]);
});

it("should leave a session without a duration out of the run time", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const sessions = [session("planning", 300, 1.5), session("planning", null, 0.5)];

  renderInApp(<TaskAside detail={{ ...detail, sessions }} readiness={READY} onDone={() => {}} />);

  expect(usageRows()).toEqual(["Planning · 5 min · $2.00", "Total · 5 min · $2.00"]);
});

it("should hide the usage of a task without sessions", async () => {
  const user = await renderApp();

  await openTask(user, ARCHIVE);

  expect(headings()).toEqual(["Your move", "Task", "History"]);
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

function aside(): HTMLElement {
  return screen.getByRole("complementary");
}

/** The sentences of the history, the latest first. */
function historyLines(): string[] {
  return within(history())
    .getAllByRole("listitem")
    .map((entry) => entry.lastElementChild?.textContent ?? "");
}

/** Clicks the button named `name` in the latest history entry whose sentence starts with `sentence`, if it has one. */
async function clickInEntry(user: UserEvent, sentence: string, name: string) {
  const entry = within(history())
    .getAllByRole("listitem")
    .find((item) => item.lastElementChild?.textContent?.startsWith(sentence));
  const button = entry && within(entry).queryByRole("button", { name });
  if (button) {
    await user.click(button);
  }
}

function history(): HTMLElement {
  return screen.getByRole("heading", { name: "History" }).closest("section") ?? document.body;
}
