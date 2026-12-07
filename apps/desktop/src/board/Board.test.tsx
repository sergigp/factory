import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import type { Phase, ProjectBoard, Task } from "../api/factory";
import { READY, WITHOUT_PLAYBOOKS, boardProject, boardTask, theFake } from "../test-support/fake-board";
import { renderInApp } from "../test-support/render-in-app";
import { aTask } from "../test-support/task-builder";
import { Board } from "./Board";

afterEach(() => {
  vi.useRealTimers();
});

const REGIONS = ["Needs you", "Running", "Pull requests", "Queue", "Not started", "Done today"];

it("should show the sections in order with their hints", async () => {
  await renderBoard();

  const sections = await sectionsShown();
  expect(sections.map((section) => section.getAttribute("aria-label"))).toEqual(REGIONS);
  expect(sections.map((section) => section.querySelector(".hint")?.textContent)).toEqual([
    "nothing moves until you act",
    expect.stringMatching(/^\d of 2 agent slots busy$/),
    "the factory watches CI and reviews · no agent slot used",
    "waiting for a free agent slot · drag to change the order",
    "backlog",
    "older tasks are in the archive",
  ]);
});

it("should leave out a section with no task", async () => {
  const todo = await boardProject("todo-cli");
  const project = { ...todo, tasks: todo.tasks.filter((task) => task.phase !== "review" && task.phase !== "merging") };
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  await sectionsShown();
  expect([screen.queryByRole("region", { name: "Pull requests" }), screen.getByRole("region", { name: "Running" })]).toEqual([null, expect.anything()]);
});

it("should put each task in the section that takes it", async () => {
  await renderBoard();
  await sectionsShown();
  await screen.findByRole("region", { name: "Queue" });

  const bySection = Object.fromEntries(
    REGIONS.map((name) => [name, within(screen.getByRole("region", { name })).queryAllByRole("button").filter((button) => button.classList.contains("card-title")).map((button) => button.textContent?.replace(/^#\d+ /, ""))]),
  );

  expect(bySection).toEqual({
    "Needs you": [
      "Read defaults from a config file in the home directory.",
      "Set a due date on a todo and see what is overdue.",
      "Generate shell completions for bash, zsh and fish.",
      "Import todos from a CSV file.",
      "Give each todo a priority and sort by it.",
      "Start a todo from a saved template.",
      "Repeat a todo every day, week or month.",
      "Group the archived todos by month.",
    ],
    Running: ["Search the todos by text.", "A --json flag on the list command, for scripts."],
    "Pull requests": ["Show statistics about the todos.", "Tag a todo and list by tag.", "A --sort created option on the list command."],
    Queue: ["Undo the last command, as long as nothing else changed the todo file since", "Keep a note on a todo."],
    "Not started": ["Move finished todos out of the main list into an archive file.", "Share a list", "Colour output by priority: high in red, low in grey, when the terminal supports it."],
    "Done today": ["Pin a todo to the top of the list.", "Remind me of what is due."],
  });
});

it("should put a revise task in Running while its agent runs and in Queue while it waits", async () => {
  const todo = await boardProject("todo-cli");
  const revise = (running: boolean) => ({ ...todo, tasks: [{ ...todo.tasks[0]!, slug: "revising", title: "Revising", phase: "revise" as Phase, blocked: null, waits_on: "agent" as const, agent_running: running, current_log: running ? "log" : null }] });
  theFake().setScheduler({ max_agents: 2, running: [], queue: [{ project: "todo-cli", task: "revising", waiting_since: new Date().toISOString(), paused: false, problem: null }], usage_limit_resets_at: null });

  const working = revise(true);
  const { rerender } = renderInApp(<Board projects={[working]} project={working} onProject={() => undefined} />);
  const before = [screen.queryByRole("region", { name: "Running" }) !== null, screen.queryByRole("region", { name: "Queue" }) !== null];
  const waiting = revise(false);
  rerender(<Board projects={[waiting]} project={waiting} onProject={() => undefined} />);

  await screen.findByRole("region", { name: "Queue" });
  expect([before, screen.queryByRole("region", { name: "Running" })]).toEqual([[true, false], null]);
});

it("should put a review waiting for approval in Needs you", async () => {
  await renderBoard();

  const needs = await screen.findByRole("region", { name: "Needs you" });
  expect(within(needs).getByRole("button", { name: "Approve and merge" })).toBeInTheDocument();
  expect(within(screen.getByRole("region", { name: "Pull requests" })).queryByText("Start a todo from a saved template.")).toBeNull();
});

it("should put an agent's task with no agent and no queue entry in Needs you", async () => {
  theFake().setScheduler({ max_agents: 2, running: [], queue: [], usage_limit_resets_at: null });
  await renderBoard();

  const needs = await screen.findByRole("region", { name: "Needs you" });
  await waitFor(() => expect(within(needs).getAllByRole("button", { name: "Start agent" })).toHaveLength(2));
  expect(screen.queryByRole("region", { name: "Queue" })).toBeNull();
});

it("should show the board and archive tabs with the board current", async () => {
  await renderBoard();

  const tabs = within(within(screen.getByRole("banner")).getByRole("navigation"));

  expect(tabs.queryAllByRole("button").map((tab) => [tab.textContent?.replace(/\d+$/, "").trim(), tab.getAttribute("aria-current")])).toEqual([
    ["Board", "page"],
    ["Archive", null],
  ]);
});

it("should badge the board tab with the tasks that need you", async () => {
  const todo = await boardProject("todo-cli");
  const waiting = ["a", "b", "c"].map((slug) => aTask({ slug, phase: "ready-to-build" }));
  const project = { ...todo, tasks: waiting };
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  const board = within(screen.getByRole("banner")).queryByRole("button", { name: /^Board/ });

  expect(board?.textContent).toBe("Board3");
});

it("should show no badge on the board tab if nothing needs you", async () => {
  const todo = await boardProject("todo-cli");
  const project = { ...todo, tasks: [aTask({ phase: "backlog" })] };
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  const board = within(screen.getByRole("banner")).queryByRole("button", { name: /^Board/ });

  expect(board?.textContent).toBe("Board");
});

it("should not show the counts in the top bar", async () => {
  await renderBoard();
  await sectionsShown();

  expect(screen.getByRole("banner")).not.toHaveTextContent(/need you|agents? running|pull requests? open|queued|done today/);
});

it("should open the settings dialog from its icon button", async () => {
  const { asked } = await renderBoard();

  const settings = screen.getByRole("button", { name: "Settings" });
  expect(settings.textContent).toBe("⚙");
  await userEvent.click(settings);

  expect(asked.dialogs).toEqual([{ name: "settings" }]);
});

it("should not list the agents at work in the top bar", async () => {
  const todo = await boardProject("todo-cli");
  const project: ProjectBoard = { ...todo, tasks: [await atWork(todo, "Queue fix", "building", 12)] };
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  const bar = screen.getByRole("banner");

  expect([within(bar).queryByRole("list", { name: "Agents at work" }), within(bar).queryByText("No agent at work"), within(bar).queryByText(/Queue fix/)]).toEqual([null, null, null]);
  expect(within(screen.getByRole("region", { name: "Running" })).getByRole("button", { name: /Queue fix$/ })).toBeInTheDocument();
});

it("should not show the claude usage in the top bar", async () => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date(2026, 11, 6, 14, 0));
  theFake().setScheduler({ max_agents: 2, running: [], queue: [], usage_limit_resets_at: null, claude_usage: { as_of: at(6, 13, 56), five_hour: { percent: 64, resets_at: at(6, 18), status: "allowed" }, seven_day: null } });
  const todo = await boardProject("todo-cli");
  renderInApp(<Board projects={[todo]} project={todo} onProject={() => undefined} />);

  await screen.findByRole("region", { name: "Claude usage" });
  vi.useRealTimers();

  expect(within(screen.getByRole("banner")).queryByText(/Claude usage/)).toBeNull();
});

it("should show both claude usage windows above the activity", async () => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date(2026, 11, 6, 14, 0));
  theFake().setScheduler({
    max_agents: 2,
    running: [],
    queue: [],
    usage_limit_resets_at: null,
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
  vi.useRealTimers();

  expect(usage).toHaveTextContent("as of 13:56");
  expect(usage).toHaveTextContent("5-hour window26%resets 18:00 · in 4 h 0 m");
  expect(usage).toHaveTextContent("Weekly45%resets Wed 22:00 · in 3 d 8 h");
  expect(within(usage).getAllByRole("meter").map((meter) => meter.getAttribute("value"))).toEqual(["26", "45"]);
  const activity = screen.getByRole("region", { name: "Activity" });
  expect(usage.compareDocumentPosition(activity) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
});

it("should say agents are paused when a window is at its limit", async () => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date(2026, 11, 6, 14, 0));
  theFake().setScheduler({
    max_agents: 2,
    running: [],
    queue: [{ project: "todo-cli", task: "archive-done-todos", waiting_since: at(6, 12), paused: false, problem: null }],
    usage_limit_resets_at: null,
    claude_usage: { as_of: at(6, 13, 56), five_hour: { percent: 100, resets_at: at(6, 19, 30), status: "rejected" }, seven_day: null },
  });
  const todo = await boardProject("todo-cli");
  renderInApp(<Board projects={[todo]} project={todo} onProject={() => undefined} />);

  const usage = await screen.findByRole("region", { name: "Claude usage" });
  await waitFor(() => expect(usage).toHaveTextContent("100%"));
  vi.useRealTimers();

  expect(usage).toHaveTextContent("5-hour limit reached. Agents paused until 19:30 · 1 queued task waits");
  expect(usage.querySelector(".usage-limited")).not.toBeNull();
});

it("should show each task's number before its title in every section", async () => {
  const todo = await boardProject("todo-cli");
  renderInApp(<Board projects={[todo]} project={todo} onProject={() => undefined} />);

  const titles = (await screen.findAllByRole("button", { name: /^#\d+ / })).map((button) => button.textContent ?? "");

  expect(titles.length).toBeGreaterThan(5);
  const archive = todo.tasks.find((task) => task.slug === "archive-done-todos")!;
  expect(titles).toContain(`#${archive.number} ${archive.description.replace(/[\s,:;]+$/, "")}`);
});

it("should show the title alone if the task has no number", async () => {
  const todo = await boardProject("todo-cli");
  const project: ProjectBoard = { ...todo, tasks: todo.tasks.map((task) => ({ ...task, number: null })) };
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  await screen.findByRole("region", { name: "Claude usage" });

  expect(screen.queryAllByRole("button", { name: /^#\d+ / })).toHaveLength(0);
  expect(screen.getAllByRole("button", { name: /Move .* up|Move .* down|\w/ }).length).toBeGreaterThan(0);
});

it("should show the bare title of a task that has no number", async () => {
  const todo = await boardProject("todo-cli");
  const project: ProjectBoard = { ...todo, tasks: todo.tasks.map((task) => ({ ...task, number: null })) };
  const archive = project.tasks.find((task) => task.slug === "archive-done-todos")!;
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  expect(await screen.findByRole("button", { name: archive.description.replace(/[\s,:;]+$/, "") })).toBeVisible();
});

it("should offer the project menu, Settings and New task and no Queue button", async () => {
  await renderBoard();

  const bar = screen.getByRole("banner");
  const buttons = within(bar).getAllByRole("button");
  expect(buttons.map((button) => button.textContent)).toEqual(["ttodo-cli▾", expect.stringMatching(/^Board/), "Archive", "⚙", "New task"]);
  expect(within(bar).queryByRole("button", { name: /^Queue/ })).toBeNull();
});

it("should open the archive from the top bar", async () => {
  const { asked } = await renderBoard();

  await userEvent.click(screen.getByRole("button", { name: "Archive" }));

  expect(asked.routes).toEqual([{ name: "archive" }]);
});

it("should say older tasks are in the archive", async () => {
  await renderBoard();
  await sectionsShown();

  expect(within(screen.getByRole("region", { name: "Done today" })).getByText("older tasks are in the archive")).toBeInTheDocument();
});

it("should open the settings and new task dialogs from the top bar", async () => {
  const { asked } = await renderBoard();

  await userEvent.click(screen.getByRole("button", { name: "Settings" }));
  await userEvent.click(screen.getByRole("button", { name: "New task" }));

  expect(asked.dialogs).toEqual([{ name: "settings" }, { name: "new-task" }]);
});

it("should switch to another project from the menu", async () => {
  const chosen: string[] = [];
  const projects = await allProjects();
  renderInApp(<Board projects={projects} project={projects[0]!} onProject={(name) => chosen.push(name)} />);

  await userEvent.click(screen.getByRole("button", { name: "todo-cli" }));
  await userEvent.click(screen.getByRole("menuitemradio", { name: /dotfiles/ }));

  expect(chosen).toEqual(["dotfiles"]);
});

it("should show the project error and the not-ready notice above the sections", async () => {
  const todo = await boardProject("todo-cli");
  const broken: ProjectBoard = { ...todo, error: "config.toml: missing field `repository`", readiness: WITHOUT_PLAYBOOKS };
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
  await renderBoard();

  expect(screen.queryByRole("alert")).toBeNull();
});

it("should show the empty project in place of the sections", async () => {
  const projects = await allProjects();
  renderInApp(<Board projects={projects} project={projects[2]!} onProject={() => undefined} />, "dotfiles");

  expect(screen.getByRole("heading", { name: "No tasks in dotfiles yet" })).toBeInTheDocument();
  expect([screen.queryByRole("main"), screen.queryByRole("region", { name: "Activity" })]).toEqual([null, null]);
});

it("should show a skeleton while a title is made, and the title once made", async () => {
  const todo = await boardProject("todo-cli");
  const naming: Task = { ...(await boardTask("archive-done-todos")), title: null, title_pending: true };
  const project = { ...todo, tasks: [naming] };
  const { rerender } = renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  const notStarted = screen.getByRole("region", { name: "Not started" });
  expect([within(notStarted).getByText("Naming the task…"), within(notStarted).queryByRole("button", { name: "Plan" })]).toEqual([expect.anything(), null]);
  const named = { ...project, tasks: [{ ...naming, title: "Archive done todos", title_pending: false }] };
  rerender(<Board projects={[named]} project={named} onProject={() => undefined} />);

  expect(within(screen.getByRole("region", { name: "Not started" })).getByRole("button", { name: /^(#\d+ )?Archive done todos$/ })).toBeInTheDocument();
  expect(within(screen.getByRole("region", { name: "Not started" })).getByRole("button", { name: "Plan" })).toBeInTheDocument();
  expect(screen.queryByText("Naming the task…")).toBeNull();
});

it("should show the number apart from the title", async () => {
  const todo = await boardProject("todo-cli");
  const project = { ...todo, tasks: [aTask({ number: 53, title: "Board redesign" })] };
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

/** A task of `project`'s first task, with an agent at work in `phase` for `minutes`. */
async function atWork(project: ProjectBoard, title: string, phase: Phase, minutes: number): Promise<Task> {
  return {
    ...project.tasks[0]!,
    title,
    phase,
    blocked: null,
    waits_on: "agent",
    agent_running: true,
    agent_started_at: new Date(Date.now() - minutes * 60_000 - 5_000).toISOString(),
  };
}

void READY;
