import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import type { Phase, ProjectBoard, Task } from "../api/factory";
import type { FakeTask } from "../api/fake-task";
import { READY, TEST_NOW, WITHOUT_PLAYBOOKS, boardProject, startNewFake, theClock, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { renderInApp } from "../test-support/render-in-app";
import { aTask } from "../test-support/task-builder";
import { Board } from "./Board";

const REGIONS = ["Needs you", "Running", "Pull requests", "Queue", "Not started", "Other", "Done recently"];

it("should show the sections in order with their hints", async () => {
  seedEverySection();
  await renderBoard();

  const sections = await sectionsShown();
  expect(sections.map((section) => section.getAttribute("aria-label"))).toEqual(REGIONS);
  expect(sections.map((section) => section.querySelector(".hint")?.textContent)).toEqual([
    "nothing moves until you act",
    expect.stringMatching(/^\d of 3 agent slots busy$/),
    "the factory watches CI and reviews · no agent slot used",
    "waiting for a free agent slot · drag to change the order",
    "backlog",
    "in a state this app does not know",
    undefined,
  ]);
});

it("should leave out a section with no task", async () => {
  seedEverySection();
  const todo = await boardProject("todo-cli");
  const project = { ...todo, tasks: todo.tasks.filter((task) => task.phase !== "review" && task.phase !== "merging") };
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  await sectionsShown();
  expect([screen.queryByRole("region", { name: "Pull requests" }), screen.getByRole("region", { name: "Running" })]).toEqual([null, expect.anything()]);
});

it("should put each task in the section that takes it", async () => {
  const seeded = seedEverySection();
  await renderBoard();
  await sectionsShown();
  await screen.findByRole("region", { name: "Queue" });

  const bySection = Object.fromEntries(
    REGIONS.map((name) => [name, within(screen.getByRole("region", { name })).queryAllByRole("button").filter((button) => button.classList.contains("card-title")).map((button) => button.textContent?.replace(/^#\d+ /, ""))]),
  );

  expect(bySection).toEqual(Object.fromEntries(Object.entries(seeded).map(([section, tasks]) => [section, tasks.map((fake) => fake.task.title)])));
});

it("should put a revise task in Running while its agent runs and in Queue while it waits", async () => {
  seedTodoCli();
  const revise = (running: boolean) => todoCli([aTask({ slug: "revising", title: "Revising", phase: "revise" as Phase, waits_on: "agent", agent_running: running, current_log: running ? "log" : undefined })]);
  theFake().setScheduler({ max_agents: 2, running: [], queue: [{ project: "todo-cli", task: "revising", waiting_since: theClock().now().toISOString(), paused: false, problem: undefined }], usage_limit_resets_at: undefined });

  const working = revise(true);
  const { rerender } = renderInApp(<Board projects={[working]} project={working} onProject={() => undefined} />);
  const before = [screen.queryByRole("region", { name: "Running" }) !== null, screen.queryByRole("region", { name: "Queue" }) !== null];
  const waiting = revise(false);
  rerender(<Board projects={[waiting]} project={waiting} onProject={() => undefined} />);

  await screen.findByRole("region", { name: "Queue" });
  expect([before, screen.queryByRole("region", { name: "Running" })]).toEqual([[true, false], null]);
});

it("should put a review waiting for approval in Needs you", async () => {
  seedEverySection();
  await renderBoard();

  const needs = await screen.findByRole("region", { name: "Needs you" });
  expect(within(needs).getByRole("button", { name: "Approve and merge" })).toBeInTheDocument();
  expect(within(screen.getByRole("region", { name: "Pull requests" })).queryByText("Start a todo from a saved template.")).toBeNull();
});

it("should put an agent's task with no agent and no queue entry in Needs you", async () => {
  seedEverySection();
  theFake().setScheduler({ max_agents: 2, running: [], queue: [], usage_limit_resets_at: undefined });
  await renderBoard();

  const needs = await screen.findByRole("region", { name: "Needs you" });
  await waitFor(() => expect(within(needs).getAllByRole("button", { name: "Start agent" })).toHaveLength(2));
  expect(screen.queryByRole("region", { name: "Queue" })).toBeNull();
});

it("should show the board and archive tabs with the board current", async () => {
  seedEverySection();
  await renderBoard();

  const tabs = within(within(screen.getByRole("banner")).getByRole("navigation"));

  expect(tabs.queryAllByRole("button").map((tab) => [tab.textContent?.replace(/\d+$/, "").trim(), tab.getAttribute("aria-current")])).toEqual([
    ["Board", "page"],
    ["Archive", null],
  ]);
});

it("should badge the board tab with the tasks that need you, not those in a phase the app does not know", () => {
  seedTodoCli();
  const project = todoCli([...["a", "b", "c"].map((slug) => aTask({ slug, phase: "ready-to-build" })), aTask({ slug: "triaged", phase: "unknown", waits_on: "human" })]);
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  const board = within(screen.getByRole("banner")).queryByRole("button", { name: /^Board/ });

  expect(board?.textContent).toBe("Board3");
});

it("should show no badge on the board tab if nothing needs you", () => {
  seedTodoCli();
  const project = todoCli([aTask({ phase: "backlog" })]);
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  const board = within(screen.getByRole("banner")).queryByRole("button", { name: /^Board/ });

  expect(board?.textContent).toBe("Board");
});

it("should not show the counts in the top bar", async () => {
  seedEverySection();
  await renderBoard();
  await sectionsShown();

  expect(screen.getByRole("banner")).not.toHaveTextContent(/need you|agents? running|pull requests? open|queued|done today/);
});

it("should open the settings dialog from its icon button", async () => {
  seedEverySection();
  const { asked } = await renderBoard();

  const settings = screen.getByRole("button", { name: "Settings" });
  expect(settings.textContent).toBe("⚙");
  await userEvent.click(settings);

  expect(asked.dialogs).toEqual([{ name: "settings" }]);
});

it("should not list the agents at work in the top bar", () => {
  seedTodoCli();
  const project = todoCli([atWork("Queue fix", "building", 12)]);
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  const bar = screen.getByRole("banner");

  expect([within(bar).queryByRole("list", { name: "Agents at work" }), within(bar).queryByText("No agent at work"), within(bar).queryByText(/Queue fix/)]).toEqual([null, null, null]);
  expect(within(screen.getByRole("region", { name: "Running" })).getByRole("button", { name: /Queue fix$/ })).toBeInTheDocument();
});

it("should not show the claude usage in the top bar", async () => {
  onSundayAfternoon();
  theFake().setScheduler({ max_agents: 2, running: [], queue: [], usage_limit_resets_at: undefined, claude_usage: { as_of: at(6, 13, 56), five_hour: { percent: 64, resets_at: at(6, 18), status: "allowed" }, seven_day: undefined } });
  const todo = await boardProject("todo-cli");
  renderInApp(<Board projects={[todo]} project={todo} onProject={() => undefined} />);

  await screen.findByRole("region", { name: "Claude usage" });

  expect(within(screen.getByRole("banner")).queryByText(/Claude usage/)).toBeNull();
});

it("should show both claude usage windows above the activity", async () => {
  onSundayAfternoon();
  theFake().setScheduler({
    max_agents: 2,
    running: [],
    queue: [],
    usage_limit_resets_at: undefined,
    claude_usage: {
      as_of: at(6, 13, 56),
      five_hour: { percent: 26, resets_at: at(6, 18), status: "allowed" },
      seven_day: { percent: 45, resets_at: at(9, 22), status: "allowed" },
    },
  });
  const todo = await boardProject("todo-cli");
  renderInApp(<Board projects={[todo]} project={todo} onProject={() => undefined} />);

  const usage = await screen.findByRole("region", { name: "Claude usage" });
  await waitFor(() => expect(usage).toHaveTextContent("26%"));

  expect(usage).toHaveTextContent("as of 13:56");
  expect(usage).toHaveTextContent("5-hour window26%resets 18:00 · in 4 h 0 m");
  expect(usage).toHaveTextContent("Weekly45%resets Wed 22:00 · in 3 d 8 h");
  expect(within(usage).getAllByRole("meter").map((meter) => meter.getAttribute("value"))).toEqual(["26", "45"]);
  const activity = screen.getByRole("region", { name: "Activity" });
  expect(usage.compareDocumentPosition(activity) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
});

it("should say agents are paused when a window is at its limit", async () => {
  onSundayAfternoon();
  theFake().setScheduler({
    max_agents: 2,
    running: [],
    queue: [{ project: "todo-cli", task: "archive-done-todos", waiting_since: at(6, 12), paused: false, problem: undefined }],
    usage_limit_resets_at: undefined,
    claude_usage: { as_of: at(6, 13, 56), five_hour: { percent: 100, resets_at: at(6, 19, 30), status: "rejected" }, seven_day: undefined },
  });
  const todo = await boardProject("todo-cli");
  renderInApp(<Board projects={[todo]} project={todo} onProject={() => undefined} />);

  const usage = await screen.findByRole("region", { name: "Claude usage" });
  await waitFor(() => expect(usage).toHaveTextContent("100%"));

  expect(usage).toHaveTextContent("5-hour limit reached. Agents paused until 19:30 · 1 queued task waits");
  expect(usage.querySelector(".usage-limited")).not.toBeNull();
});

it("should show each task's number before its title in every section", async () => {
  seedEverySection();
  const todo = await boardProject("todo-cli");
  renderInApp(<Board projects={[todo]} project={todo} onProject={() => undefined} />);

  const titles = (await screen.findAllByRole("button", { name: /^#\d+ / })).map((button) => button.textContent ?? "");

  expect(titles.length).toBeGreaterThan(5);
  const archive = todo.tasks.find((task) => task.slug === "archive-done-todos")!;
  expect(titles).toContain(`#${archive.number} ${archive.title}`);
});

it("should show the title alone if the task has no number", async () => {
  seedEverySection();
  const todo = await boardProject("todo-cli");
  const project: ProjectBoard = { ...todo, tasks: todo.tasks.map((task) => ({ ...task, number: undefined })) };
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  await screen.findByRole("region", { name: "Claude usage" });

  expect(screen.queryAllByRole("button", { name: /^#\d+ / })).toHaveLength(0);
  expect(screen.getAllByRole("button", { name: /Move .* up|Move .* down|\w/ }).length).toBeGreaterThan(0);
});

it("should show the bare title of a task that has no number", async () => {
  seedEverySection();
  const todo = await boardProject("todo-cli");
  const project: ProjectBoard = { ...todo, tasks: todo.tasks.map((task) => ({ ...task, number: undefined })) };
  const archive = project.tasks.find((task) => task.slug === "archive-done-todos")!;
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  expect(await screen.findByRole("button", { name: archive.title! })).toBeVisible();
});

it("should offer the project menu, Settings and New task and no Queue button", async () => {
  seedEverySection();
  await renderBoard();

  const bar = screen.getByRole("banner");
  const buttons = within(bar).getAllByRole("button");
  expect(buttons.map((button) => button.textContent)).toEqual(["ttodo-cli▾", expect.stringMatching(/^Board/), "Archive", "⚙", "New task"]);
  expect(within(bar).queryByRole("button", { name: /^Queue/ })).toBeNull();
});

it("should open the archive from the top bar", async () => {
  seedEverySection();
  const { asked } = await renderBoard();

  await userEvent.click(screen.getByRole("button", { name: "Archive" }));

  expect(asked.routes).toEqual([{ name: "archive" }]);
});

it("should open the settings and new task dialogs from the top bar", async () => {
  seedEverySection();
  const { asked } = await renderBoard();

  await userEvent.click(screen.getByRole("button", { name: "Settings" }));
  await userEvent.click(screen.getByRole("button", { name: "New task" }));

  expect(asked.dialogs).toEqual([{ name: "settings" }, { name: "new-task" }]);
});

it("should switch to another project from the menu", async () => {
  seedEverySection();
  const chosen: string[] = [];
  const projects = await allProjects();
  renderInApp(<Board projects={projects} project={projects[0]!} onProject={(name) => chosen.push(name)} />);

  await userEvent.click(screen.getByRole("button", { name: "todo-cli" }));
  await userEvent.click(screen.getByRole("menuitemradio", { name: /dotfiles/ }));

  expect(chosen).toEqual(["dotfiles"]);
});

it("should show the project error and the not-ready notice above the sections", () => {
  seedTodoCli();
  const broken: ProjectBoard = { ...todoCli([aTask()]), error: "config.toml: missing field `repository`", readiness: WITHOUT_PLAYBOOKS };
  renderInApp(<Board projects={[broken]} project={broken} onProject={() => undefined} />);

  const error = screen.getByText("Could not read this project: config.toml: missing field `repository`");
  const notice = screen.getByRole("alert");
  const sections = screen.getByRole("main");
  expect([notice, sections].map((element) => error.compareDocumentPosition(element) & Node.DOCUMENT_POSITION_FOLLOWING)).toEqual([
    Node.DOCUMENT_POSITION_FOLLOWING,
    Node.DOCUMENT_POSITION_FOLLOWING,
  ]);
  expect(within(notice).getAllByRole("listitem").map((item) => item.textContent)).toEqual(WITHOUT_PLAYBOOKS.missing);
});

it("should not show the not-ready notice for a ready project", async () => {
  seedEverySection();
  await renderBoard();

  expect(screen.queryByRole("alert")).toBeNull();
});

it("should show the empty project in place of the sections", async () => {
  seedEverySection();
  const projects = await allProjects();
  renderInApp(<Board projects={projects} project={projects[2]!} onProject={() => undefined} />, "dotfiles");

  expect(screen.getByRole("heading", { name: "No tasks in dotfiles yet" })).toBeInTheDocument();
  expect([screen.queryByRole("main"), screen.queryByRole("region", { name: "Activity" })]).toEqual([null, null]);
});

it("should show a skeleton while a title is made, and the title once made", () => {
  seedTodoCli();
  const naming = aTask({ slug: "archive-done-todos", number: 1, title: undefined, title_pending: true });
  const project = todoCli([naming]);
  const { rerender } = renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  const notStarted = screen.getByRole("region", { name: "Not started" });
  expect([within(notStarted).getByText("Naming the task…"), within(notStarted).queryByRole("button", { name: "Plan" })]).toEqual([expect.anything(), null]);
  const named = { ...project, tasks: [{ ...naming, title: "Archive done todos", title_pending: false }] };
  rerender(<Board projects={[named]} project={named} onProject={() => undefined} />);

  expect(within(screen.getByRole("region", { name: "Not started" })).getByRole("button", { name: /^(#\d+ )?Archive done todos$/ })).toBeInTheDocument();
  expect(within(screen.getByRole("region", { name: "Not started" })).getByRole("button", { name: "Plan" })).toBeInTheDocument();
  expect(screen.queryByText("Naming the task…")).toBeNull();
});

it("should show the number apart from the title", () => {
  seedTodoCli();
  const project = todoCli([aTask({ number: 53, title: "Board redesign" })]);
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  const title = screen.getByRole("button", { name: "#53 Board redesign" });

  expect(Array.from(title.children, (part) => part.textContent)).toEqual(["#53"]);
});

function at(day: number, hour: number, minute = 0): string {
  return new Date(2026, 11, day, hour, minute).toISOString();
}

async function allProjects(): Promise<ProjectBoard[]> {
  return [await boardProject("todo-cli"), await boardProject("yarrtube"), await boardProject("dotfiles")];
}

async function renderBoard() {
  const projects = await allProjects();
  return renderInApp(<Board projects={projects} project={projects[0]!} onProject={() => undefined} />);
}

/** The sections shown, once the scheduler is read: the queue is the last one to come. */
async function sectionsShown(): Promise<HTMLElement[]> {
  await screen.findByRole("region", { name: "Queue" });
  return within(screen.getByRole("main")).getAllByRole("region");
}

/** Sunday 6 December 2026, 14:00 local, then a new fake whose todo-cli holds a backlog task. */
function onSundayAfternoon(): void {
  startNewFake({ projects: [aFakeProject([aFakeTask({ slug: "archive-done-todos", number: 1, title: "Archive done todos", updated_at: at(5, 10) })])], clock: fakeClock(new Date(2026, 11, 6, 14, 0)) });
}

/** A new fake at `TEST_NOW` whose todo-cli holds no task: the board a test renders is its own. */
function seedTodoCli(): void {
  startNewFake({ projects: [aFakeProject()], clock: fakeClock(TEST_NOW) });
}

/** The ready project todo-cli as the factory reads it, holding `tasks`. */
function todoCli(tasks: Task[]): ProjectBoard {
  return { name: "todo-cli", repository: "~/dev/personal/todo-cli", readiness: READY, tasks, error: undefined };
}

/** A new fake at `TEST_NOW`: todo-cli holds tasks for every section, yarrtube a backlog task,
 * dotfiles none. Gives todo-cli's tasks by the section that takes them, in the section's order. */
function seedEverySection(): Record<string, FakeTask[]> {
  const ago = (minutes: number) => new Date(TEST_NOW.getTime() - minutes * 60_000).toISOString();
  const sections: Record<string, FakeTask[]> = {
    "Needs you": [
      aFakeTask({ slug: "add-due-dates", number: 1, title: "Add due dates", phase: "ready-to-build", plan: "openspec/changes/add-due-dates", updated_at: ago(25) }),
      aFakeTask({ slug: "todo-templates", number: 2, title: "Todo templates", phase: "review", waiting_for: "approval", pull_request_url: "https://github.com/sample/todo-cli/pull/42", updated_at: ago(75) }),
      aFakeTask({ slug: "import-from-csv", number: 3, title: "Import from CSV", phase: "building", blocked: "building stopped after 3 failed runs", updated_at: ago(10) }),
    ],
    Running: [
      aFakeTask({ slug: "export-list-as-json", number: 4, title: "Export the list as JSON", phase: "building", agent_running: true, agent_started_at: ago(14), updated_at: ago(14) }),
      aFakeTask({ slug: "search-todos", number: 5, title: "Search todos", phase: "planning", agent_running: true, agent_started_at: ago(5), updated_at: ago(5) }),
    ],
    "Pull requests": [
      aFakeTask({ slug: "todo-stats", number: 6, title: "Todo stats", phase: "merging", pull_request_url: "https://github.com/sample/todo-cli/pull/43", updated_at: ago(30) }),
      aFakeTask({ slug: "tag-todos", number: 7, title: "Tag todos", phase: "review", waiting_for: "checks", pull_request_url: "https://github.com/sample/todo-cli/pull/44", updated_at: ago(50) }),
    ],
    Queue: [
      aFakeTask({ slug: "undo-last-command", number: 8, title: "Undo the last command", phase: "building", updated_at: ago(6) }),
      aFakeTask({ slug: "todo-notes", number: 9, title: "Todo notes", phase: "planning", updated_at: ago(8) }),
    ],
    "Not started": [
      aFakeTask({ slug: "archive-done-todos", number: 10, title: "Archive done todos", phase: "backlog", updated_at: ago(24 * 60) }),
      aFakeTask({ slug: "colour-output-by-priority", number: 11, title: "Colour output by priority", phase: "backlog", updated_at: ago(2 * 24 * 60) }),
    ],
    Other: [aFakeTask({ slug: "triaged", number: 14, title: "Triaged by a newer server", phase: "unknown", waits_on: "human", blocked: "1 question(s) for you", updated_at: ago(3) })],
    "Done recently": [
      aFakeTask({ slug: "pin-todos", number: 12, title: "Pin todos", phase: "closed", updated_at: ago(20) }),
      aFakeTask({ slug: "todo-reminders", number: 13, title: "Todo reminders", phase: "cancelled", updated_at: ago(40) }),
    ],
  };
  startNewFake({
    projects: [
      aFakeProject(Object.values(sections).flat()),
      aFakeProject([aFakeTask({ slug: "retry-failed-downloads", number: 1, title: "Retry failed downloads" })], { name: "yarrtube", repository: "~/dev/personal/yarrtube" }),
      aFakeProject([], { name: "dotfiles", repository: "~/dev/personal/dotfiles" }),
    ],
    clock: fakeClock(TEST_NOW),
  });
  return sections;
}

/** A task with an agent at work in `phase` for `minutes`. */
function atWork(title: string, phase: Phase, minutes: number): Task {
  return aTask({
    title,
    phase,
    waits_on: "agent",
    agent_running: true,
    agent_started_at: new Date(theClock().now().getTime() - minutes * 60_000 - 5_000).toISOString(),
  });
}
