import { Refusal, type Factory, type GateCheck, type ProjectBoard } from "./factory";
import { seedProjects, type FakeProject } from "./fake-seed";
import * as fakeTask from "./fake-task";
import type { FakeTask } from "./fake-task";

/** How long a fake agent takes over one phase. */
const AGENT_MS = 6000;
/** How long the fake factory takes to answer, so loading states are seen. */
const ANSWER_MS = 150;
const CHECKS_MS = 1500;
/** How long until somebody merges a pull request opened in this session.
 * Closing the task before that is refused, as the real factory does. */
const MERGE_MS = 15_000;

const LINT_OUTPUT = `error: unused import: \`clap_complete::Shell\`
 --> src/cli/completions.rs:3:5
  |
3 | use clap_complete::Shell;
  |     ^^^^^^^^^^^^^^^^^^^^
  = note: \`-D unused-imports\` implied by \`-D warnings\``;

/** A factory in memory, with sample data and agents that are only timers.
 * It stands in for the factory server while the screens are worked on. As
 * the server does, it starts the agent of a task whose next move became an
 * agent's. */
export function createFakeFactory(now: () => Date = () => new Date()): Factory {
  let projects: FakeProject[] = seedProjects(now());
  const listeners = new Set<() => void>();

  const changed = () => listeners.forEach((listener) => listener());

  const exists = (project: string, slug: string): boolean =>
    projects.some((candidate) => candidate.name === project && candidate.tasks.some((task) => task.task.slug === slug));

  const find = (project: string, slug: string): FakeTask => {
    const found = projects.find((candidate) => candidate.name === project)?.tasks.find((task) => task.task.slug === slug);
    if (!found) {
      throw new Refusal(`task '${slug}' not found`);
    }
    return found;
  };

  const replaceTasks = (project: string, tasks: (current: FakeTask[]) => FakeTask[]) => {
    projects = projects.map((candidate) =>
      candidate.name === project ? { ...candidate, tasks: tasks(candidate.tasks) } : candidate,
    );
    changed();
  };

  const change = (project: string, slug: string, transition: (task: FakeTask) => FakeTask) => {
    const next = transition(find(project, slug));
    replaceTasks(project, (tasks) => tasks.map((task) => (task.task.slug === slug ? next : task)));
  };

  const answerLater = <T>(work: () => T, after = ANSWER_MS): Promise<T> =>
    new Promise((resolve, reject) =>
      setTimeout(() => {
        try {
          resolve(work());
        } catch (error) {
          reject(error);
        }
      }, after),
    );

  /** One agent per phase, for as long as the next move is an agent's. */
  const drive = (project: string, slug: string) => {
    setTimeout(() => {
      if (!exists(project, slug) || !find(project, slug).task.agent_running) {
        return;
      }
      change(project, slug, (current) => fakeTask.endAgent(current, now()));
      const after = find(project, slug).task;
      if (after.waits_on === "agent") {
        change(project, slug, (current) => fakeTask.startAgent(current, now()));
        drive(project, slug);
      }
      if (after.phase === "published") {
        setTimeout(() => exists(project, slug) && change(project, slug, fakeTask.mergePullRequest), MERGE_MS);
      }
    }, AGENT_MS);
  };

  /** A human's move, then what the server's scheduler does after it. */
  const move = (project: string, slug: string, transition: (task: FakeTask) => FakeTask) => {
    change(project, slug, transition);
    const after = find(project, slug).task;
    if (after.waits_on === "agent" && !after.agent_running) {
      change(project, slug, (current) => fakeTask.startAgent(current, now()));
      drive(project, slug);
    }
  };

  projects.forEach((project) =>
    project.tasks.filter((task) => task.task.agent_running).forEach((task) => drive(project.name, task.task.slug)),
  );

  return {
    board: () =>
      answerLater((): ProjectBoard[] =>
        projects.map((project) => ({
          name: project.name,
          repository: project.repository,
          tasks: project.tasks.map((task) => task.task),
          error: null,
        })),
      ),
    task: (project, slug) => answerLater(() => find(project, slug)),
    add: (project, description, slug) =>
      answerLater(() => {
        const taken = projects.find((candidate) => candidate.name === project)?.tasks.map((task) => task.task.slug) ?? [];
        const created = fakeTask.createTask(description, slug, taken, now());
        replaceTasks(project, (tasks) => [...tasks, created]);
        return created.task;
      }),
    plan: (project, slug) => answerLater(() => move(project, slug, (task) => fakeTask.plan(task, project, now()))),
    build: (project, slug) => answerLater(() => move(project, slug, (task) => fakeTask.build(task, now()))),
    feedback: (project, slug, text) =>
      answerLater(() => move(project, slug, (task) => fakeTask.feedback(task, text, now()))),
    answer: (project, slug, given) =>
      answerLater(() => move(project, slug, (task) => fakeTask.answer(task, given, now()))),
    close: (project, slug) => answerLater(() => change(project, slug, (task) => fakeTask.close(task, now()))),
    cancel: (project, slug, discardWork) =>
      answerLater(() => change(project, slug, (task) => fakeTask.cancel(task, discardWork, now()))),
    remove: (project, slug) =>
      answerLater(() => {
        fakeTask.ensureRemovable(find(project, slug));
        replaceTasks(project, (tasks) => tasks.filter((task) => task.task.slug !== slug));
      }),
    run: (project, slug) =>
      answerLater(() => {
        if (find(project, slug).task.waits_on !== "agent") {
          return;
        }
        change(project, slug, (task) => fakeTask.startAgent(task, now()));
        drive(project, slug);
      }),
    gate: (project, slug) =>
      answerLater((): GateCheck[] => {
        const failed = find(project, slug).task.failed_checks?.split(", ") ?? [];
        return ["questions answered", "work committed", "build", "test", "lint"].map((name) => ({
          name,
          passed: !failed.includes(name),
          detail: failed.includes(name) ? LINT_OUTPUT : "",
        }));
      }, CHECKS_MS),
    log: (project, slug, name) =>
      answerLater(() => {
        const session = find(project, slug).sessions.find((candidate) => candidate.log === name);
        if (!session) {
          throw new Refusal(`log '${name}' not found for task '${slug}'`);
        }
        return `{"type":"system","subtype":"init","phase":"${session.phase}"}\n{"type":"result","result":"${session.outcome ?? "done"}"}\n`;
      }),
    onChange: (onChange) => {
      listeners.add(onChange);
      return () => listeners.delete(onChange);
    },
  };
}
