import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, onTestFinished, vi } from "vitest";
import { Refusal, type TaskDetail } from "../api/factory";
import { saveSettings } from "../api/settings";
import { READY, boardProject, theFake } from "../test-support/fake-board";
import { fakeDesktopWindow } from "../test-support/fake-shell";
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
  theFake().setTitle("todo-cli", "add-due-dates", "Due dates");
  const detail = await theFake().task("todo-cli", "add-due-dates");

  renderAside({ ...detail, task: { ...detail.task, branch: "feature/due-dates" } });

  expect([within(aside()).getByRole("heading", { level: 1 }).textContent, within(aside()).getByText("add-due-dates · branch feature/due-dates") !== null]).toEqual([
    `#${detail.task.number} Due dates`,
    true,
  ]);
});

it("should head an untitled task with its description", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");

  renderAside(detail);

  expect([within(aside()).getByRole("heading", { level: 1 }).textContent, within(aside()).getByText("add-due-dates") !== null]).toEqual([`#${detail.task.number} ${DUE_DATES}`.replace(/[,:;]$/, ""), true]);
});

it("should say a task waits on you and for how long", async () => {
  renderAside(await theFake().task("todo-cli", "config-file-support"));

  expect(within(aside()).getByText("● waiting on you · 12 m")).toHaveClass("tone-human");
});

it("should say an agent is running", async () => {
  renderAside(await theFake().task("todo-cli", "search-todos"));

  expect(within(aside()).getByText("● agent running · 5 m")).toHaveClass("tone-running");
});

it("should say a backlog task is not started", async () => {
  renderAside(await theFake().task("todo-cli", "archive-done-todos"));

  expect(within(aside()).getByText("not started · added yesterday")).toBeInTheDocument();
});

it("should show the pull request card", async () => {
  const first = renderAside(await theFake().task("todo-cli", "tag-todos"));
  const card = screen.getByRole("region", { name: "Pull request #48" });
  const lines = ["Open", "✓ tests", "✕ ci green", "No review yet", "branch up to date", "Open on GitHub ↗"].map((text) => within(card).queryByText(text) !== null);
  first.unmount();

  renderAside(await theFake().task("todo-cli", "add-due-dates"));

  expect([lines, screen.queryByRole("region", { name: /^Pull request/ })]).toEqual([[true, true, true, true, true, true], null]);
});

it("should list the phases with their times", async () => {
  renderAside(await theFake().task("todo-cli", "add-due-dates"));

  const phases = within(screen.getByRole("list", { name: "Phases" })).getAllByRole("listitem");

  expect([phases.map((phase) => phase.textContent), phases.map((phase) => phase.getAttribute("aria-current")), phases[3]?.className]).toEqual([
    [expect.stringMatching(/^Backlog1 d/), "Planning35 m", "Ready to build25 m", "Building", "Verification", "Publishing"],
    [null, null, "step", null, null, null],
    "phase-upcoming",
  ]);
});

it("should show the cost and open its detail", async () => {
  const shown: TaskDocument[] = [];
  renderAside(await theFake().task("todo-cli", "tag-todos"), (document) => shown.push(document));

  await userEvent.click(within(aside()).getByRole("button", { name: "Detail ▸" }));

  expect([within(aside()).getByText("$33.60") !== null, shown]).toEqual([true, ["usage"]]);
});

it("should list the latest four activity entries and open all", async () => {
  const shown: TaskDocument[] = [];
  renderAside(await theFake().task("todo-cli", "add-due-dates"), (document) => shown.push(document));

  await userEvent.click(within(aside()).getByRole("button", { name: "All activity ▸" }));

  expect([activityLines(), shown]).toEqual([["Moved to Ready to build: checks passed.", "You answered: Q1.", "Stopped for you: the planner has questions.", "You started planning."], ["activity"]]);
});

it("should date an activity entry from another day", async () => {
  vi.useFakeTimers({ now: new Date(2026, 11, 4, 12, 0), toFake: ["Date"] });
  onTestFinished(() => {
    vi.useRealTimers();
  });
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const yesterday = { at: new Date(2026, 11, 3, 14, 50).toISOString(), event: "approved", from: "ready-to-build" as const, to: "building" as const, note: null };
  const dated = { ...detail, history: [...detail.history.map((entry) => ({ ...entry, at: new Date(2026, 11, 3, 9, 0).toISOString() })), yesterday] };

  renderInApp(<TaskAside detail={dated} readiness={READY} activity={activityItems(dated)} onShowDocument={() => {}} />);

  expect(within(activitySection()).getAllByRole("listitem")[0]?.firstElementChild?.textContent).toEqual("3 Dec 14:50");
});

it("should offer cancel and the worktree on a task at work", async () => {
  const user = await renderApp();
  await openTask(user, COMPLETIONS);
  const actions = screen.getByRole("region", { name: "Actions" });
  const offered = ["Open worktree in VS Code", "Cancel task", "Remove record"].map((name) => within(actions).queryByRole("button", { name }) !== null);

  await user.click(within(actions).getByRole("button", { name: "Cancel task" }));

  expect([offered, screen.getByRole("dialog", { name: "Cancel this task?" }) !== null]).toEqual([[true, true, false], true]);
});

it("should offer only delete on a backlog task", async () => {
  const user = await renderApp();
  await openTask(user, ARCHIVE);
  const actions = screen.getByRole("region", { name: "Actions" });
  const offered = within(actions).getAllByRole("button").map((button) => button.textContent);

  await user.click(within(actions).getByRole("button", { name: "Delete task" }));

  expect(await screen.findByRole("button", { name: "New task" })).toBeInTheDocument();
  expect([offered, (await boardProject("todo-cli")).tasks.map((task) => task.slug).includes("archive-done-todos")]).toEqual([["Delete task"], false]);
});

it("should fail to delete if the factory refuses, and stay on the task", async () => {
  theFake().refuse("remove", new Refusal("the task is locked by another command"));
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(within(aside()).getByRole("button", { name: "Delete task" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("the task is locked by another command");
  expect(screen.getByRole("heading", { name: "Activity" })).toBeInTheDocument();
});

it("should still offer remove record on a task closed today", async () => {
  const detail = await theFake().task("todo-cli", "pin-todos");

  renderInApp(<TaskAside detail={detail} readiness={READY} activity={[]} onShowDocument={() => {}} />);

  expect(within(aside()).getByRole("button", { name: "Remove record" })).toBeInTheDocument();
});

it("should show an archived task without any move", async () => {
  const detail = await theFake().task("todo-cli", "add-done-command");
  const human = { kind: "human" as const, reasons: ["touches migrations"], set_by_person: false };
  const archived = { ...detail, task: { ...detail.task, archived: true, route: human, pull_request_url: "https://github.com/sample/todo-cli/pull/9" } };

  renderInApp(<TaskAside detail={archived} readiness={READY} activity={[]} onShowDocument={() => {}} />);

  expect(within(screen.getByRole("region", { name: "Actions" })).queryAllByRole("button")).toEqual([]);
  expect(within(route()).getByText("Needs a person")).toBeInTheDocument();
  expect(screen.getByRole("region", { name: "Pull request #9" })).toBeInTheDocument();
});

it("should show the route with its reasons and complexity", async () => {
  theFake().setTask("todo-cli", SORT, { route: { kind: "human", reasons: [MIGRATIONS], set_by_person: false }, complexity: "medium" });
  const routed = renderInApp(<TaskAside detail={await theFake().task("todo-cli", SORT)} readiness={READY} activity={[]} onShowDocument={() => {}} />);
  const lines = routeLines();
  routed.unmount();

  renderInApp(<TaskAside detail={await theFake().task("todo-cli", "export-list-as-json")} readiness={READY} activity={[]} onShowDocument={() => {}} />);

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
  const { asked } = renderInApp(<TaskAside detail={await theFake().task("todo-cli", SORT)} readiness={READY} activity={[]} onShowDocument={() => {}} />);

  await userEvent.click(within(route()).getByRole("button", { name: "Can merge alone" }));

  await waitFor(() => expect(asked.notices).toEqual([refusal]));
  expect([asked.refusals, within(route()).getByRole("button", { name: "Can merge alone" })]).toEqual([[], expect.anything()]);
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
