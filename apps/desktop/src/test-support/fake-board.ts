import type { ProjectBoard, Readiness, Task } from "../api/factory";
import { systemClock } from "../api/clock";
import { createFakeFactory, type FakeFactory, type FakeFactoryOptions } from "../api/fake-factory";
import { seedProjects } from "../api/fake-seed";

/** The readiness of a project that misses nothing. */
export const READY: Readiness = { ready: true, missing: [] };

/** A project as `factory init` leaves it: it declares no playbook. */
export const WITHOUT_PLAYBOOKS: Readiness = {
  ready: false,
  missing: ["planning", "building", "verification", "publishing"].map(
    (phase) => `no playbook declared for ${phase}; set \`playbook\` under [${phase}] in the config`,
  ),
};

/** The fake of the test running: a new one for each test. */
let current: FakeFactory = createFakeFactory(onTheSampleBoard());

/** The fake the app runs on in the tests. */
export function theFake(): FakeFactory {
  return current;
}

/** Starts the test on a new fake made with `options`: the sample board,
 * answering at once, unless told otherwise. */
export function startNewFake(options: FakeFactoryOptions = onTheSampleBoard()): FakeFactory {
  current = createFakeFactory(options);
  return current;
}

/** The fake's options for the sample board demo mode shows, as it stands
 * now, on the machine's clock (which a test may fake). Answers and checks
 * come at once; agents finish and pull requests merge on their demo timers. */
export function onTheSampleBoard(): FakeFactoryOptions {
  return { projects: seedProjects(systemClock.now()), clock: systemClock, delays: { agent: 6000, merge: 15_000 } };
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
