import type { Clock } from "../api/clock";
import type { ProjectBoard, Readiness, Task } from "../api/factory";
import { createFakeFactory, type FakeFactory, type FakeFactoryOptions } from "../api/fake-factory";
import { seedProjects } from "../api/fake-seed";
import { fakeClock } from "./fake-clock";

/** The readiness of a project that misses nothing. */
export const READY: Readiness = { ready: true, missing: [] };

/** A project as `factory init` leaves it: it declares no playbook. */
export const WITHOUT_PLAYBOOKS: Readiness = {
  ready: false,
  missing: ["planning", "building", "verification", "publishing"].map(
    (phase) => `no playbook declared for ${phase}; set \`playbook\` under [${phase}] in the config`,
  ),
};

/** When the tests run, unless one says otherwise: Wednesday 9 December
 * 2026, noon, local time. */
export const TEST_NOW = new Date(2026, 11, 9, 12, 0);

/** The fake of the test running, and the clock it and the app read: new
 * ones for each test. */
let current: { fake: FakeFactory; clock: Clock } = started(onTheSampleBoard());

/** The fake the app runs on in the tests. */
export function theFake(): FakeFactory {
  return current.fake;
}

/** The clock of the test running: the fake's and the app's. */
export function theClock(): Clock {
  return current.clock;
}

/** Starts the test on a new fake made with `options`: the sample board,
 * answering at once, at `TEST_NOW`, unless told otherwise. The app reads
 * the time on the same clock as the fake. */
export function startNewFake(options: FakeFactoryOptions = onTheSampleBoard()): FakeFactory {
  current = started(options);
  return current.fake;
}

/** The fake's options for the sample board demo mode shows, as it stands
 * at the clock's time (a new clock stopped at `TEST_NOW` unless given).
 * Answers and checks come at once; agents finish and pull requests merge
 * on their demo timers. */
export function onTheSampleBoard(clock: Clock = fakeClock(TEST_NOW)): FakeFactoryOptions {
  return { projects: seedProjects(clock.now()), clock, delays: { agent: 6000, merge: 15_000 } };
}

function started(options: FakeFactoryOptions): { fake: FakeFactory; clock: Clock } {
  return { fake: createFakeFactory(options), clock: options.clock };
}

/** A project of the fake's board as it is now. */
export async function boardProject(name: string): Promise<ProjectBoard> {
  const project = (await theFake().board()).find((candidate) => candidate.name === name);
  if (!project) {
    throw new Error(`no project ${name} on the fake's board`);
  }
  return project;
}

/** A task of the fake's board as it is now. */
export async function boardTask(slug: string, project = "todo-cli"): Promise<Task> {
  const task = (await boardProject(project)).tasks.find((candidate) => candidate.slug === slug);
  if (!task) {
    throw new Error(`no task ${slug} in ${project}`);
  }
  return task;
}
