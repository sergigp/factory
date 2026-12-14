import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { Refusal, type Factory, type Task } from "./factory";

/** A factory the contract runs against, fresh for each scenario: one
 * project with no task, whose scheduler is paused, so no agent ever runs.
 * The paths it answers start with its `home` (the factory's home
 * directory) or its project's `repository`. */
export interface ContractSubject {
  factory: Factory;
  project: string;
  home: string;
  repository: string;
  stop(): Promise<void>;
}

/** How long the server's title agent may take to give up on a title. */
const TITLING_MS = 10_000;

/** What the factory does, through the `Factory` port alone, the same
 * against the factory server and against the fake that stands in for it:
 * the server is the truth, the fake follows it. Only what needs no agent
 * is covered. */
export function describeFactoryContract(name: string, start: () => Promise<ContractSubject>): void {
  describe(`${name}, as the factory server does`, () => {
    let subject: ContractSubject;
    /** `value` with what differs from one run to the next named instead. */
    const sameEveryRun = <T>(value: T): T => withoutRunDetails(value, subject);

    beforeEach(async () => {
      subject = await start();
    });

    afterEach(async () => {
      await subject.stop();
    });

    it("should answer an added task, in backlog and numbered, its title being made", async () => {
      const { factory, project } = subject;

      const added = await factory.add(project, "Add tags to todos", "add-tags", false);

      expect(sameEveryRun(added)).toEqual({ ...backlogTask("add-tags", "Add tags to todos"), title_pending: true });
    });

    it("should answer an added task that builds by itself", async () => {
      const { factory, project } = subject;

      const auto = await factory.add(project, "Add tags to todos", "add-tags", true);
      const manual = await factory.add(project, "Add due dates", "add-due-dates", false);

      expect([auto.auto_build, manual.auto_build]).toEqual([true, false]);
    });

    it("should list an added task on the board, in backlog", async () => {
      const { factory, project } = subject;

      await factory.add(project, "Add tags to todos", "add-tags", false);
      const board = await untilTitled(factory);

      expect(sameEveryRun(board)).toEqual([
        { name: project, repository: "<repository>", readiness: { ready: true, missing: [] }, tasks: [backlogTask("add-tags", "Add tags to todos")] },
      ]);
    });

    it("should number each added task after the last", async () => {
      const { factory, project } = subject;

      const first = await factory.add(project, "Add tags to todos", "add-tags", false);
      const second = await factory.add(project, "Add due dates", "add-due-dates", false);

      expect([first.number, second.number]).toEqual([1, 2]);
    });

    it("should refuse to add a task whose slug is taken", async () => {
      const { factory, project } = subject;
      await factory.add(project, "Add tags to todos", "add-tags", false);

      const refused = await failure(factory.add(project, "Add tags again", "add-tags", false));

      expect(refused).toEqual(new Refusal("task 'add-tags' already exists", "already-exists"));
    });

    it("should refuse to add a task whose slug is not kebab-case", async () => {
      const { factory, project } = subject;

      const refused = await failure(factory.add(project, "Add tags to todos", "Add Tags", false));

      expect(refused).toEqual(new Refusal("task slug must be kebab-case, start with a letter and be at most 50 characters: 'Add Tags'"));
    });

    it("should refuse to add a task without a description", async () => {
      const { factory, project } = subject;

      const refused = await failure(factory.add(project, "   ", "add-tags", false));

      expect(refused).toEqual(new Refusal("task description must not be empty"));
    });

    it("should show the detail of a new task, its history begun", async () => {
      const { factory, project } = subject;
      await factory.add(project, "Add tags to todos", "add-tags", false);
      await untilTitled(factory);

      const detail = await factory.task(project, "add-tags");

      expect(sameEveryRun(detail)).toEqual({
        task: { ...backlogTask("add-tags", "Add tags to todos"), attachments: [] },
        questions: [],
        findings: [],
        history: [{ at: "<time>", event: "created", from: "backlog", to: "backlog" }],
        plan_files: [],
        sessions: [],
        attachments: [],
      });
    });

    it("should begin the timeline and the activity of a new task with its creation", async () => {
      const { factory, project } = subject;
      await factory.add(project, "Add tags to todos", "add-tags", false);

      const timeline = await factory.timeline(project, "add-tags");
      const activity = await factory.activity(project);

      const created = { kind: "history", at: "<time>", phase: "backlog", event: "created", from: "backlog", to: "backlog" };
      expect(sameEveryRun([timeline, activity])).toEqual([[created], { entries: [{ task: "add-tags", number: 1, entry: created }], earlierFrom: undefined }]);
    });

    it("should say where earlier activity starts only for a page as full as asked", async () => {
      const { factory, project } = subject;
      await factory.add(project, "Add tags to todos", "add-tags", false);

      const pages = [await factory.activity(project, { limit: 1 }), await factory.activity(project, { limit: 2 })];

      expect(sameEveryRun(pages.map((page) => page.earlierFrom))).toEqual(["<time>", undefined]);
    });

    it("should edit the description of a backlog task", async () => {
      const { factory, project } = subject;
      await factory.add(project, "Add tags to todos", "add-tags", false);

      await factory.edit(project, "add-tags", "Add colored tags to todos");
      const board = await untilTitled(factory);
      const { history } = await factory.task(project, "add-tags");

      expect(sameEveryRun([board[0]?.tasks, history])).toEqual([
        [backlogTask("add-tags", "Add colored tags to todos")],
        [
          { at: "<time>", event: "created", from: "backlog", to: "backlog" },
          { at: "<time>", event: "edited", from: "backlog", to: "backlog" },
        ],
      ]);
    });

    it("should plan a backlog task: it waits in the queue for its agent", async () => {
      const { factory, project } = subject;
      await factory.add(project, "Add tags to todos", "add-tags", false);
      await untilTitled(factory);

      await factory.plan(project, "add-tags");
      const board = await factory.board();
      const scheduler = await factory.scheduler();

      expect(sameEveryRun([board[0]?.tasks, scheduler])).toEqual([
        [
          {
            ...backlogTask("add-tags", "Add tags to todos"),
            phase: "planning",
            waits_on: "agent",
            worktree: `<home>/${project}/worktrees/add-tags`,
            branch: "add-tags",
            round_cap: 2,
            phase_clock: { seconds: 0, since: "<time>" },
          },
        ],
        {
          max_agents: 3,
          running: [],
          queue: [{ project, task: "add-tags", waiting_since: "<time>", paused: true }],
        },
      ]);
    });

    it("should refuse to build a task in backlog", async () => {
      const { factory, project } = subject;
      await factory.add(project, "Add tags to todos", "add-tags", false);

      const refused = await failure(factory.build(project, "add-tags"));

      expect(refused).toEqual(new Refusal("cannot build a task in backlog"));
    });

    it("should refuse to edit or remove a task out of backlog", async () => {
      const { factory, project } = subject;
      await factory.add(project, "Add tags to todos", "add-tags", false);
      await factory.plan(project, "add-tags");

      const edit = await failure(factory.edit(project, "add-tags", "Add colored tags"));
      const remove = await failure(factory.remove(project, "add-tags"));

      expect([edit, remove]).toEqual([new Refusal("cannot edit a task in planning"), new Refusal("cannot remove a task in planning")]);
    });

    it("should remove a backlog task", async () => {
      const { factory, project } = subject;
      await factory.add(project, "Add tags to todos", "add-tags", false);
      await factory.add(project, "Add due dates", "add-due-dates", false);
      await untilTitled(factory);

      await factory.remove(project, "add-tags");
      const board = await factory.board();

      expect(sameEveryRun(board[0]?.tasks)).toEqual([{ ...backlogTask("add-due-dates", "Add due dates"), number: 2 }]);
    });

    it("should refuse a task it does not have", async () => {
      const { factory, project } = subject;

      const refused = await failure(factory.task(project, "add-tags"));

      expect(refused).toEqual(new Refusal("task 'add-tags' not found"));
    });

    it("should cancel a backlog task, which stays on the board today", async () => {
      const { factory, project } = subject;
      await factory.add(project, "Add tags to todos", "add-tags", false);
      await untilTitled(factory);

      await factory.cancel(project, "add-tags", false);
      const board = await factory.board();

      expect(sameEveryRun(board[0]?.tasks)).toEqual([{ ...backlogTask("add-tags", "Add tags to todos"), phase: "cancelled", waits_on: "nobody" }]);
    });

    it("should attach an image to a backlog task, give its bytes back and detach it", async () => {
      const { factory, project } = subject;
      await factory.add(project, "Add tags to todos", "add-tags", false);
      const image = new File([PNG], "bug.png", { type: "image/png" });

      const attached = await factory.attach(project, "add-tags", image);
      const read = await factory.attachment(project, "add-tags", attached.name);
      const withImage = (await factory.task(project, "add-tags")).attachments;
      await factory.detach(project, "add-tags", attached.name);
      const without = (await factory.task(project, "add-tags")).attachments;

      const stored = { name: "01-bug.png", media_type: "image/png", bytes: PNG.length, path: `<home>/${project}/tasks/add-tags/attachments/01-bug.png` };
      expect(sameEveryRun([attached, read.type, [...new Uint8Array(await read.arrayBuffer())], withImage, without])).toEqual([
        stored,
        "image/png",
        [...PNG],
        [stored],
        [],
      ]);
    });

    it("should say an idle scheduler runs nothing", async () => {
      const { factory } = subject;

      const scheduler = await factory.scheduler();

      expect(scheduler).toEqual({ max_agents: 3, running: [], queue: [] });
    });

    it("should have an empty archive, and spent nothing, before any task is closed", async () => {
      const { factory, project } = subject;

      const archive = await factory.archive(project);
      const stats = await factory.archiveStats(project);

      expect([archive, stats]).toEqual([
        { tasks: [], counts: { all: 0, merged: 0, closed: 0, cancelled: 0 }, more: false },
        { tasks_merged: 0, spent_usd: 0, cost_by_phase: { planning: 0, building: 0, verification: 0, publishing: 0, review: 0 } },
      ]);
    });
  });
}

/** The bytes of a PNG image: its signature is all the factory reads. */
const PNG = new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10]);

/** A task just added, as the board shows it once its title agent is done
 * (it makes no title in these runs). */
function backlogTask(slug: string, description: string): Task {
  return {
    slug,
    number: 1,
    title_pending: false,
    auto_build: false,
    description,
    phase: "backlog",
    failed_gates: 0,
    waits_on: "human",
    agent_running: false,
    open_questions: 0,
    findings_awaiting_decision: 0,
    updated_at: "<time>",
    comments_waiting: 0,
    cost_usd: 0,
    archived: false,
  };
}

/** The board once no task's title is being made: the server's title agent
 * works on a thread of its own, a moment after a task is added or edited. */
async function untilTitled(factory: Factory) {
  const until = Date.now() + TITLING_MS;
  for (;;) {
    const board = await factory.board();
    const titling = board.some((project) => project.tasks.some((task) => task.title_pending === true));
    if (!titling || Date.now() > until) {
      return board;
    }
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
}

/** `value` with what differs from one run to the next named: a time is
 * `<time>`, and a path starts with `<home>` or `<repository>`. */
function withoutRunDetails<T>(value: T, subject: ContractSubject): T {
  const named = (field: unknown): unknown => {
    if (typeof field === "string") {
      return /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?(Z|[+-]\d{2}:\d{2})$/.test(field)
        ? "<time>"
        : field.replace(subject.home, "<home>").replace(subject.repository, "<repository>");
    }
    if (Array.isArray(field)) {
      return field.map(named);
    }
    if (field instanceof Object) {
      return Object.fromEntries(Object.entries(field).map(([key, inner]) => [key, named(inner)]));
    }
    return field;
  };
  // The walk above keeps the shape of `value`; only strings change.
  return named(value) as T;
}

async function failure(work: Promise<unknown>): Promise<unknown> {
  return work.then(
    () => new Error("it went through"),
    (error: unknown) => error,
  );
}
