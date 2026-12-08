import { planFileName, taskListProgress } from "../task/plan-files";
import { type Attachment, type Comment, type Factory, type GateCheck, type LogListener, type PlanProgress, type ProjectBoard, type Readiness, Refusal, type SchedulerStatus, type Task } from "./factory";
import { seedComments, seedProjects, type FakeProject } from "./fake-seed";
import * as fakeTask from "./fake-task";
import type { FakeTask } from "./fake-task";

/** How long a fake agent takes over one phase. */
const AGENT_MS = 6000;
/** How long the fake factory takes to answer, so loading states are seen. */
const ANSWER_MS = 150;
const CHECKS_MS = 1500;
/** How many agents the fake's scheduler starts at once. */
const MAX_AGENTS = 2;
/** How long the fake takes between two lines of a log it sends. */
const LINE_MS = 40;
/** How long until somebody merges a pull request opened in this session.
 * Closing the task before that is refused, as the real factory does. */
const MERGE_MS = 15_000;

/** What the app can ask of a factory, but hearing what changed. */
export type Verb = Exclude<keyof Factory, "onChange">;

/** The fake, with what only the tests need: a server that refuses, and the
 * sample board again. */
export interface FakeFactory extends Factory {
  /** Every call of `verb` fails with `error` from now on, as a server that
   * refuses it (or cannot be reached) would. */
  refuse(verb: Verb, error: Error): void;
  /** Calls of `verb` go through again. */
  allow(verb: Verb): void;
  /** The project reads as `readiness` from now on, as when its setup
   * changes on the server. */
  setReadiness(project: string, readiness: Readiness): void;
  /** The task carries `problem`, as when the scheduler could not start its
   * agent. */
  setProblem(project: string, slug: string, problem: string): void;
  /** The task carries `title`, as when the server's title agent made it. */
  setTitle(project: string, slug: string, title: string): void;
  /** The task carries `task`'s fields, as when the server moved it on by itself. */
  setTask(project: string, slug: string, task: Partial<Task>): void;
  /** The task's pull request has `comments`, as the server reads them. */
  setComments(project: string, slug: string, comments: readonly Comment[]): void;
  /** The scheduler says `status` from now on, whatever the tasks are, as
   * when it queues or pauses tasks the fake would have started. */
  setScheduler(status: SchedulerStatus): void;
  /** The agent of a session at work writes `line` to its log. */
  writeLog(project: string, slug: string, name: string, line: string): void;
  /** Following the log `name` of the task fails with `message`, as when
   * the connection to the server drops. */
  breakLog(project: string, slug: string, name: string, message: string): void;
  /** How many follow the log `name` of the task now. */
  following(project: string, slug: string, name: string): number;
  /** Back to the sample board, with nothing refused. Agents started before
   * do nothing any more. */
  reset(): void;
}

/** A factory in memory, with sample data and agents that are only timers.
 * It stands in for the factory server while the screens are worked on. As
 * the server does, it starts the agent of a task whose next move became an
 * agent's. */
export function createFakeFactory(now: () => Date = () => new Date()): FakeFactory {
  let projects: FakeProject[] = [];
  /** Which sample board the timers belong to: a timer of a board reset
   * since finds the generation moved on, and does nothing. */
  let generation = 0;
  const refusals = new Map<Verb, Error>();
  const readiness = new Map<string, Readiness>();
  /** What the scheduler says when a test set it; else it is worked out from the tasks. */
  let scheduled: SchedulerStatus | null = null;
  /** The queue as the last move left it, applied to what the scheduler says. */
  let queueOrder: TaskKey[] = [];
  const listeners = new Set<() => void>();
  /** What agents at work wrote to their logs since the board was seeded,
   * and who follows each log, by `logKey`. */
  const written = new Map<string, string[]>();
  const followers = new Map<string, Set<LogListener>>();
  /** The review comments a test gave a task's pull request, by `[project, slug]`. */
  const comments = new Map<string, readonly Comment[]>();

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
    endFinishedLogs();
    changed();
  };

  /** The followers of a log whose session is no longer at work hear its end. */
  const endFinishedLogs = () => {
    [...followers].forEach(([key, following]) => {
      const [project, slug, name] = JSON.parse(key) as [string, string, string];
      if (!exists(project, slug) || !fakeTask.atWork(find(project, slug), name)) {
        followers.delete(key);
        following.forEach((listener) => listener.end());
      }
    });
  };

  const change = (project: string, slug: string, transition: (task: FakeTask) => FakeTask) => {
    const next = transition(find(project, slug));
    replaceTasks(project, (tasks) => tasks.map((task) => (task.task.slug === slug ? next : task)));
  };

  const answerLater = <T>(verb: Verb, work: () => T, after = ANSWER_MS): Promise<T> =>
    new Promise((resolve, reject) =>
      setTimeout(() => {
        try {
          const refusal = refusals.get(verb);
          if (refusal) {
            throw refusal;
          }
          resolve(work());
        } catch (error) {
          reject(error instanceof Error ? error : new Error(String(error)));
        }
      }, after),
    );

  /** One agent per phase, for as long as the next move is an agent's. */
  const drive = (project: string, slug: string) => {
    const started = generation;
    setTimeout(() => {
      if (started !== generation || !exists(project, slug) || !find(project, slug).task.agent_running) {
        return;
      }
      change(project, slug, (current) => fakeTask.endAgent(current, now()));
      const after = find(project, slug).task;
      if (after.waits_on === "agent") {
        change(project, slug, (current) => fakeTask.startAgent(current, now()));
        drive(project, slug);
      }
      if (after.phase === "review") {
        setTimeout(
          () => started === generation && exists(project, slug) && change(project, slug, fakeTask.mergePullRequest),
          MERGE_MS,
        );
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

  /** What the scheduler says: as a test set it, or worked out from the tasks, with the
   * tasks a move placed first, in their order. */
  const schedulerStatus = (): SchedulerStatus => {
    const status = scheduled ?? workedOutScheduler();
    const place = (entry: TaskKey) => queueOrder.findIndex((placed) => sameTask(placed, entry));
    const placed = status.queue.filter((entry) => place(entry) >= 0).sort((a, b) => place(a) - place(b));
    return { ...status, queue: [...placed, ...status.queue.filter((entry) => place(entry) < 0)] };
  };

  const workedOutScheduler = (): SchedulerStatus => {
    const tasks = projects.flatMap((project) => project.tasks.map((fake) => ({ project: project.name, fake })));
    return {
      max_agents: MAX_AGENTS,
      running: tasks
        .filter(({ fake }) => fake.task.agent_running)
        .map(({ project, fake }) => ({ project, task: fake.task.slug, log: fakeTask.currentLogOf(fake) })),
      queue: tasks
        .filter(({ fake }) => fake.task.waits_on === "agent" && !fake.task.agent_running)
        .map(({ project, fake }) => ({
          project,
          task: fake.task.slug,
          waiting_since: fake.task.updated_at,
          paused: false,
          problem: fakeTask.problemOf(fake),
        })),
      usage_limit_resets_at: null,
      claude_usage: null,
    };
  };

  const seed = () => {
    generation += 1;
    scheduled = null;
    queueOrder = [];
    written.clear();
    followers.clear();
    comments.clear();
    refusals.clear();
    readiness.clear();
    projects = seedProjects(now());
    seedComments().forEach(({ project, slug, said }) => comments.set(JSON.stringify([project, slug]), said));
    projects.forEach((project) =>
      project.tasks.filter((task) => task.task.agent_running).forEach((task) => drive(project.name, task.task.slug)),
    );
  };

  seed();

  return {
    board: () =>
      answerLater("board", (): ProjectBoard[] =>
        projects.map((project) => ({
          name: project.name,
          repository: project.repository,
          readiness: readiness.get(project.name) ?? { ready: true, missing: [] },
          tasks: project.tasks
            .filter((task) => !fakeTask.isArchived(task, now()))
            .map((task) => ({
              ...task.task,
              plan_progress: buildProgress(task),
              archived: false,
              cost_usd: fakeTask.usageOf(task).costUsd,
              ...(task.attachments.length > 0 && { attachment_names: task.attachments.map((attachment) => attachment.name) }),
            })),
          error: null,
        })),
      ),
    task: (project, slug) =>
      answerLater("task", () => {
        const fake = find(project, slug);
        return { ...fake, task: { ...fake.task, plan_progress: buildProgress(fake), archived: fakeTask.isArchived(fake, now()) } };
      }),
    add: (project, description, slug) =>
      answerLater("add", () => {
        const existing = projects.find((candidate) => candidate.name === project)?.tasks ?? [];
        const taken = existing.map((task) => task.task.slug);
        const number = Math.max(0, ...existing.map((task) => task.task.number ?? 0)) + 1;
        const created = fakeTask.createTask(description, slug, taken, now(), number);
        replaceTasks(project, (tasks) => [...tasks, created]);
        return created.task;
      }),
    edit: (project, slug, description) =>
      answerLater("edit", () => change(project, slug, (task) => fakeTask.edit(task, description, now()))),
    plan: (project, slug) => answerLater("plan", () => move(project, slug, (task) => fakeTask.plan(task, project, now()))),
    build: (project, slug) => answerLater("build", () => move(project, slug, (task) => fakeTask.build(task, now()))),
    feedback: (project, slug, text) =>
      answerLater("feedback", () => move(project, slug, (task) => fakeTask.feedback(task, text, now()))),
    answer: (project, slug, given) =>
      answerLater("answer", () => move(project, slug, (task) => fakeTask.answer(task, given, now()))),
    close: (project, slug) => answerLater("close", () => change(project, slug, (task) => fakeTask.close(task, now()))),
    cancel: (project, slug, discardWork) =>
      answerLater("cancel", () => change(project, slug, (task) => fakeTask.cancel(task, discardWork, now()))),
    remove: (project, slug) =>
      answerLater("remove", () => {
        fakeTask.ensureRemovable(find(project, slug));
        replaceTasks(project, (tasks) => tasks.filter((task) => task.task.slug !== slug));
      }),
    attach: (project, slug, image) =>
      answerLater("attach", () => {
        change(project, slug, (task) => fakeTask.attach(task, image));
        const { attachments } = find(project, slug);
        return attachments[attachments.length - 1] as Attachment;
      }),
    detach: (project, slug, name) => answerLater("detach", () => change(project, slug, (task) => fakeTask.detach(task, name))),
    attachment: (project, slug, name) =>
      answerLater("attachment", () => {
        const image = find(project, slug).images[name];
        if (!image) {
          throw new Refusal(`attachment '${name}' not found for task '${slug}'`);
        }
        return image;
      }),
    run: (project, slug) =>
      answerLater("run", () => {
        if (find(project, slug).task.waits_on !== "agent") {
          return;
        }
        change(project, slug, (task) => fakeTask.startAgent(task, now()));
        drive(project, slug);
      }),
    gate: (project, slug) =>
      answerLater("gate", (): GateCheck[] => {
        const failed = find(project, slug).task.failed_checks?.split(", ") ?? [];
        return ["questions answered", "work committed", "build", "test", "lint"].map((name) => ({
          name,
          passed: !failed.includes(name),
          detail: failed.includes(name) ? fakeTask.LINT_OUTPUT : "",
        }));
      }, CHECKS_MS),
    log: (project, slug, name) =>
      answerLater("log", () => {
        const session = find(project, slug).sessions.find((candidate) => candidate.log === name);
        if (!session) {
          throw new Refusal(`log '${name}' not found for task '${slug}'`);
        }
        return `{"type":"system","subtype":"init","phase":"${session.phase}"}\n{"type":"result","result":"${session.outcome ?? "done"}"}\n`;
      }),
    followLog: (project, slug, name, listener, tail) => {
      const started = generation;
      const key = logKey(project, slug, name);
      let timer: ReturnType<typeof setTimeout>;
      /** The lines left to send, one at a time, then the end of a log no
       * agent writes to any more, or else what its agent writes next. */
      const send = (left: string[]) => {
        if (started !== generation) {
          return;
        }
        const [next, ...rest] = left;
        if (next !== undefined) {
          listener.line(next);
          timer = setTimeout(() => send(rest), LINE_MS);
        } else if (exists(project, slug) && fakeTask.atWork(find(project, slug), name)) {
          followers.set(key, new Set([...(followers.get(key) ?? []), listener]));
        } else {
          listener.end();
        }
      };
      timer = setTimeout(() => {
        try {
          const refusal = refusals.get("followLog");
          if (refusal) {
            throw refusal;
          }
          const lines = fakeTask.logOf(find(project, slug), name);
          // Only the lines written so far are cut by a tail.
          const sofar = [...lines, ...(written.get(key) ?? [])];
          send(tail === undefined ? sofar : sofar.slice(Math.max(0, sofar.length - tail)));
        } catch (error) {
          listener.fail(error instanceof Error ? error.message : String(error));
        }
      }, ANSWER_MS);
      return () => {
        clearTimeout(timer);
        followers.get(key)?.delete(listener);
      };
    },
    archive: (project, query) =>
      answerLater("archive", () => fakeTask.archiveOf(projects.find((candidate) => candidate.name === project)?.tasks ?? [], query ?? {}, now())),
    archiveStats: (project) =>
      answerLater("archiveStats", () => fakeTask.archiveStatsOf(projects.find((candidate) => candidate.name === project)?.tasks ?? [], now())),
    timeline: (project, slug) => answerLater("timeline", () => fakeTask.timelineOf(find(project, slug))),
    activity: (project, page) =>
      answerLater("activity", () => {
        const before = page?.before === undefined ? Infinity : Date.parse(page.before);
        const tasks = projects.find((candidate) => candidate.name === project)?.tasks ?? [];
        return tasks
          .flatMap(fakeTask.activityOf)
          .filter((activity) => Date.parse(activity.entry.at) < before)
          .sort((a, b) => Date.parse(b.entry.at) - Date.parse(a.entry.at) || a.task.localeCompare(b.task))
          .slice(0, page?.limit ?? 50);
      }),
    scheduler: () => answerLater("scheduler", schedulerStatus),
    moveInQueue: (project, task, position) =>
      answerLater("moveInQueue", () => {
        const { queue } = schedulerStatus();
        const moved = queue.find((entry) => sameTask(entry, { project, task }));
        if (!moved) {
          throw new Refusal(`task '${task}' of '${project}' is not in the queue`);
        }
        const others = queue.filter((entry) => entry !== moved);
        queueOrder = [...others.slice(0, position), moved, ...others.slice(position)].map((entry) => ({ project: entry.project, task: entry.task }));
        changed();
      }),
    comments: (project, slug) =>
      answerLater("comments", (): readonly Comment[] => {
        find(project, slug);
        return comments.get(JSON.stringify([project, slug])) ?? [];
      }),
    setRoute: (project, slug, route) =>
      answerLater("setRoute", () => {
        change(project, slug, (current) => fakeTask.setRoute(current, route, now()));
        return find(project, slug).task;
      }),
    approve: (project, slug) =>
      answerLater("approve", () => {
        change(project, slug, (current) => fakeTask.approve(current, now()));
        return find(project, slug).task;
      }),
    onChange: (onChange) => {
      listeners.add(onChange);
      return () => listeners.delete(onChange);
    },
    refuse: (verb, error) => {
      refusals.set(verb, error);
    },
    allow: (verb) => {
      refusals.delete(verb);
    },
    setProblem: (project, slug, problem) => {
      change(project, slug, (task) => ({ ...task, task: { ...task.task, problem } }));
    },
    setTitle: (project, slug, title) => {
      change(project, slug, (task) => ({ ...task, task: { ...task.task, title } }));
    },
    setTask: (project, slug, task) => {
      change(project, slug, (current) => ({ ...current, task: { ...current.task, ...task } }));
    },
    setComments: (project, slug, said) => {
      comments.set(JSON.stringify([project, slug]), said);
      changed();
    },
    setScheduler: (status) => {
      scheduled = status;
      changed();
    },
    setReadiness: (project, set) => {
      readiness.set(project, set);
      changed();
    },
    writeLog: (project, slug, name, line) => {
      const key = logKey(project, slug, name);
      written.set(key, [...(written.get(key) ?? []), line]);
      followers.get(key)?.forEach((listener) => listener.line(line));
    },
    breakLog: (project, slug, name, message) => {
      const key = logKey(project, slug, name);
      const broken = followers.get(key) ?? new Set();
      followers.delete(key);
      broken.forEach((listener) => listener.fail(message));
    },
    following: (project, slug, name) => followers.get(logKey(project, slug, name))?.size ?? 0,
    reset: () => {
      seed();
      changed();
    },
  };
}

/** How far a building task's build has got, as the factory reads it from
 * its task list; null for a task in another phase or without one. */
function buildProgress(fake: FakeTask): PlanProgress | null {
  if (fake.task.phase !== "building") {
    return null;
  }
  const taskList = fake.plan_files.find((file) => planFileName(file.path, fake.task.plan) === "tasks.md");
  return (taskList && taskListProgress(taskList.markdown)) ?? null;
}

/** A task of a project, by their names. */
interface TaskKey {
  project: string;
  task: string;
}

function sameTask(a: TaskKey, b: TaskKey): boolean {
  return a.project === b.project && a.task === b.task;
}

function logKey(project: string, slug: string, name: string): string {
  return JSON.stringify([project, slug, name]);
}
