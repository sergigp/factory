import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { Phase, ProjectBoard, Task } from "../api/factory";
import {
  READY,
  WITHOUT_PLAYBOOKS,
  boardProject,
  boardTask,
  theFake,
} from "../test-support/fake-board";
import { renderInApp } from "../test-support/render-in-app";
import { Board } from "./Board";

it("should show a column per phase with its tasks, the latest first", async () => {
  const projects = await allProjects();
  renderInApp(
    <Board
      projects={projects}
      project={projects[0]}
      onProject={() => undefined}
    />,
  );

  expect(
    screen
      .getAllByRole("region")
      .filter((region) => region.classList.contains("column"))
      .map(columnSummary),
  ).toEqual([
    "Backlog · 2: Move finished todos out of the main list into an archive file. / Colour output by priority: high in red, low in grey, when the terminal supports it.",
    "Planning · 1: Read defaults from a config file in the home directory.",
    "Ready to build · 1: Set a due date on a todo and see what is overdue.",
    "Building · 4: Generate shell completions for bash, zsh and fish. / Undo the last command, as long as nothing else changed the todo file since / Import todos from a CSV file. / A --json flag on the list command, for scripts.",
    "Verification · 1: Give each todo a priority and sort by it.",
    "Publishing · 0: ",
    "Review · 1: A --sort created option on the list command.",
    "Revise · 0: ",
    "Merging · 0: ",
    "Closed · 5: Add a done command. / Sync todos with a remote server. / Show a count of open todos for the shell prompt. / Fix a typo in the help text. / An interactive mode with arrow keys.",
  ]);
  expect(
    screen.getByRole("region", { name: "Publishing, no tasks" }),
  ).toBeInTheDocument();
});

it("should show the review, revise and merging columns", async () => {
  const todo = await boardProject("todo-cli");
  const moved: Record<string, Phase> = { "sort-by-created-date": "review", "priority-levels": "revise", "add-due-dates": "merging" };
  const project = { ...todo, tasks: todo.tasks.map((task) => ({ ...task, blocked: null, phase: moved[task.slug] ?? task.phase })) };
  renderInApp(<Board projects={[project]} project={project} onProject={() => undefined} />);

  expect(
    screen
      .getAllByRole("region")
      .filter((region) => region.classList.contains("column"))
      .map(columnSummary)
      .slice(5, 9),
  ).toEqual([
    "Publishing · 0: ",
    "Review · 1: A --sort created option on the list command.",
    "Revise · 1: Give each todo a priority and sort by it.",
    "Merging · 1: Set a due date on a todo and see what is overdue.",
  ]);
});

it("should show no task counts in the top bar", async () => {
  const projects = await allProjects();
  renderInApp(<Board projects={projects} project={projects[0]} onProject={() => undefined} />);

  const topbar = screen.getByRole("banner");
  expect([
    within(topbar).queryByText(/tasks? in progress/),
    within(topbar).queryByText(/\d+ (planning|building|verifying)\b.*,/),
    within(topbar).queryByText(/cancelled/),
  ]).toEqual([null, null, null]);
});

it("should show the agents first, then the usage, the queue, the project menu and the actions", async () => {
  theFake().setScheduler({
    max_agents: 2, running: [],
    queue: [],
    usage_limit_resets_at: null,
    claude_usage: { percent: 64, resets_at: new Date(Date.now() + 2 * 3_600_000).toISOString() },
  });
  const projects = await allProjects();
  renderInApp(
    <Board
      projects={projects}
      project={projects[0]}
      onProject={() => undefined}
    />,
  );

  const topbar = screen.getByRole("banner");
  const queue = await within(topbar).findByRole("button", { name: /^Queue · \d+$/ });
  const inOrder = [
    within(topbar).getByRole("list", { name: "Agents at work" }),
    within(topbar).queryByText(/^Claude usage: 64% · resets /),
    queue,
    within(topbar).getByRole("button", { name: "todo-cli" }),
    within(topbar).getByRole("button", { name: "Settings" }),
    within(topbar).getByRole("button", { name: "New task" }),
  ];
  expect(within(topbar).queryByText("Factory")).not.toBeInTheDocument();
  expect(
    inOrder.every((element, i) => {
      const before = inOrder[i - 1];
      return element !== null && (i === 0 || (before !== null && before.compareDocumentPosition(element) & Node.DOCUMENT_POSITION_FOLLOWING));
    }),
  ).toBe(true);
});

it("should show each agent at work across every project in the top bar", async () => {
  const todo: ProjectBoard = {
    ...(await boardProject("todo-cli")),
    tasks: [await atWork("todo-cli", "Queue fix", "building", 12)],
  };
  const yarrtube: ProjectBoard = {
    ...(await boardProject("yarrtube")),
    tasks: [await atWork("yarrtube", "Fix dates", "planning", 3)],
  };
  renderInApp(<Board projects={[todo, yarrtube]} project={todo} onProject={() => undefined} />);

  expect(agentsInTopBar()).toEqual([
    "Queue fix · building · 12 min",
    "yarrtube: Fix dates · planning · 3 min",
  ]);
});

it("should say no agent is at work", async () => {
  const todo = await boardProject("todo-cli");
  const idle: ProjectBoard = { ...todo, tasks: todo.tasks.map((task) => ({ ...task, agent_running: false, agent_started_at: null })) };
  renderInApp(<Board projects={[idle]} project={idle} onProject={() => undefined} />);

  expect(agentsInTopBar()).toEqual(["No agent at work"]);
});

it("should show the Claude usage in the top bar", async () => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date(2026, 11, 4, 15, 20));
  theFake().setScheduler({
    max_agents: 2, running: [],
    queue: [],
    usage_limit_resets_at: null,
    claude_usage: { percent: 64, resets_at: new Date(2026, 11, 4, 18, 0).toISOString() },
  });
  const projects = await allProjects();
  renderInApp(<Board projects={projects} project={projects[0]} onProject={() => undefined} />);

  await within(screen.getByRole("banner")).findByRole("button", { name: /^Queue · \d+$/ });
  const usage = within(screen.getByRole("banner")).queryByText(/^Claude usage/)?.textContent;
  vi.useRealTimers();
  expect(usage).toEqual("Claude usage: 64% · resets 18:00");
});

it("should not show the Claude usage once it has reset", async () => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date(2026, 11, 4, 18, 1));
  theFake().setScheduler({
    max_agents: 2, running: [],
    queue: [],
    usage_limit_resets_at: null,
    claude_usage: { percent: 64, resets_at: new Date(2026, 11, 4, 18, 0).toISOString() },
  });
  const projects = await allProjects();
  renderInApp(<Board projects={projects} project={projects[0]} onProject={() => undefined} />);

  await within(screen.getByRole("banner")).findByRole("button", { name: /^Queue · \d+$/ });
  const usage = within(screen.getByRole("banner")).queryByText(/Claude usage/);
  vi.useRealTimers();
  expect(usage).toBeNull();
});

it("should show how many tasks wait in the queue on the queue button", async () => {
  theFake().setScheduler({
    max_agents: 2, running: [],
    queue: [
      { project: "todo-cli", task: "json-output", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: null },
      { project: "yarrtube", task: "fix-dates", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: null },
      { project: "todo-cli", task: "config-file", waiting_since: "2026-12-04T10:00:00Z", paused: true, problem: null },
    ],
    usage_limit_resets_at: null,
  });
  const projects = await allProjects();
  renderInApp(<Board projects={projects} project={projects[0]} onProject={() => undefined} />);

  expect(await within(screen.getByRole("banner")).findByRole("button", { name: "Queue · 3" })).toBeInTheDocument();
});

it("should open the queue from the top bar", async () => {
  const projects = await allProjects();
  const { asked } = renderInApp(<Board projects={projects} project={projects[0]} onProject={() => undefined} />);

  await userEvent.click(await screen.findByRole("button", { name: /^Queue/ }));

  expect(asked.dialogs).toEqual([{ name: "queue" }]);
});

it("should open the settings and a new task", async () => {
  const projects = await allProjects();
  const { asked } = renderInApp(
    <Board
      projects={projects}
      project={projects[0]}
      onProject={() => undefined}
    />,
  );

  await userEvent.click(screen.getByRole("button", { name: "Settings" }));
  await userEvent.click(screen.getByRole("button", { name: "New task" }));

  expect(asked.dialogs).toEqual([{ name: "settings" }, { name: "new-task" }]);
});

it("should show what waits on you above the columns", async () => {
  const projects = await allProjects();
  renderInApp(
    <Board
      projects={projects}
      project={projects[0]}
      onProject={() => undefined}
    />,
  );

  const strip = screen.getByRole("region", { name: "Waiting on you" });
  expect(
    await within(strip).findByRole("heading", { name: "Waiting on you · 5" }),
  ).toBeInTheDocument();
  expect(
    within(strip).getByRole("button", { name: "1 waiting in yarrtube" }),
  ).toBeInTheDocument();
});

it("should switch to another project from the menu", async () => {
  const chosen: string[] = [];
  const projects = await allProjects();
  renderInApp(
    <Board
      projects={projects}
      project={projects[0]}
      onProject={(name) => chosen.push(name)}
    />,
  );

  await userEvent.click(screen.getByRole("button", { name: "todo-cli" }));
  await userEvent.click(
    screen.getByRole("menuitemradio", { name: /dotfiles/ }),
  );

  expect(chosen).toEqual(["dotfiles"]);
});

it("should show how to start in a project with no tasks", async () => {
  const projects = await allProjects();
  renderInApp(
    <Board
      projects={projects}
      project={projects[2]}
      onProject={() => undefined}
    />,
    "dotfiles",
  );

  expect(
    screen.getByRole("heading", { name: "No tasks in dotfiles yet" }),
  ).toBeInTheDocument();
  expect(screen.queryByText(/in progress/)).not.toBeInTheDocument();
  expect(
    screen.queryByRole("region", { name: "Waiting on you" }),
  ).not.toBeInTheDocument();
});

it("should show the columns of a project whose only tasks are cancelled", async () => {
  const dotfiles: ProjectBoard = { ...(await boardProject("dotfiles")), tasks: [await boardTask("remote-sync")] };
  renderInApp(<Board projects={[dotfiles]} project={dotfiles} onProject={() => undefined} />, "dotfiles");

  expect(screen.queryByRole("heading", { name: "No tasks in dotfiles yet" })).not.toBeInTheDocument();
  expect(columnSummary(screen.getByRole("region", { name: "Closed" }))).toEqual("Closed · 1: Sync todos with a remote server.");
});

it("should say a project could not be read", async () => {
  const broken: ProjectBoard = {
    name: "broken",
    repository: "~/broken",
    tasks: [],
    error: "config.toml: missing field `repository`",
    readiness: READY,
  };
  renderInApp(
    <Board projects={[broken]} project={broken} onProject={() => undefined} />,
    "broken",
  );

  expect(
    screen.getByText(
      "Could not read this project: config.toml: missing field `repository`",
    ),
  ).toBeInTheDocument();
});

it("should show what is missing above the board of a project that is not ready", async () => {
  const fresh: ProjectBoard = {
    ...(await boardProject("dotfiles")),
    readiness: WITHOUT_PLAYBOOKS,
  };
  renderInApp(
    <Board projects={[fresh]} project={fresh} onProject={() => undefined} />,
    "dotfiles",
  );

  const notice = screen.getByRole("alert");
  expect([
    within(notice).getByText(
      "This project is not ready: nothing can start in it until it is.",
    ).tagName,
    within(notice)
      .getAllByRole("listitem")
      .map((item) => item.textContent),
    notice.compareDocumentPosition(
      screen.getByRole("heading", { name: "No tasks in dotfiles yet" }),
    ) & Node.DOCUMENT_POSITION_FOLLOWING,
  ]).toEqual([
    "P",
    WITHOUT_PLAYBOOKS.missing,
    Node.DOCUMENT_POSITION_FOLLOWING,
  ]);
});

it("should not show the notice for a ready project", async () => {
  const projects = await allProjects();
  renderInApp(
    <Board
      projects={projects}
      project={projects[0]}
      onProject={() => undefined}
    />,
  );

  expect(
    screen.queryByText(
      "This project is not ready: nothing can start in it until it is.",
    ),
  ).not.toBeInTheDocument();
});

it("should show a queued card's place from the scheduler", async () => {
  const todo = await boardProject("todo-cli");
  const project: ProjectBoard = {
    ...todo,
    tasks: todo.tasks.map((task) =>
      task.slug === "export-list-as-json"
        ? { ...task, agent_running: false, waits_on: "agent" }
        : task,
    ),
  };
  theFake().setScheduler({
    max_agents: 2, running: [],
    queue: [
      { project: "yarrtube", task: "fix-dates", waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: null },
      {
        project: "todo-cli",
        task: "export-list-as-json",
        waiting_since: "2026-12-04T10:00:00Z",
        paused: false,
        problem: null,
      },
    ],
    usage_limit_resets_at: null,
  });
  renderInApp(
    <Board
      projects={[project]}
      project={project}
      onProject={() => undefined}
    />,
  );

  const card = (
    await screen.findByText("Waiting for an agent: 2 of 2 in the queue")
  ).closest("article");
  expect(card?.classList.contains("card-human")).toEqual(false);
});

async function allProjects(): Promise<ProjectBoard[]> {
  return [
    await boardProject("todo-cli"),
    await boardProject("yarrtube"),
    await boardProject("dotfiles"),
  ];
}

/** The first task of `project`, titled `title`, with an agent at work in `phase` for `minutes`. */
async function atWork(project: string, title: string, phase: Phase, minutes: number): Promise<Task> {
  const [first] = (await boardProject(project)).tasks;
  return {
    ...first,
    title,
    phase,
    blocked: null,
    waits_on: "agent",
    agent_running: true,
    agent_started_at: new Date(Date.now() - minutes * 60_000 - 5_000).toISOString(),
  };
}

/** What the top bar says of the agents at work, item by item. */
function agentsInTopBar(): (string | null)[] {
  const agents = within(screen.getByRole("banner")).getByRole("list", { name: "Agents at work" });
  return within(agents)
    .queryAllByRole("listitem")
    .map((agent) => agent.textContent);
}

function columnSummary(column: HTMLElement): string {
  const titles = within(column)
    .queryAllByRole("article")
    .map((card) => card.querySelector(".card-title")?.textContent);
  return `${within(column).getByRole("heading").textContent}: ${titles.join(" / ")}`;
}
