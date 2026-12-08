import type { ProjectBoard, Readiness, Task } from "../api/factory";
import { createFakeFactory, type FakeFactory } from "../api/fake-factory";

/** The readiness of a project that misses nothing. */
export const READY: Readiness = { ready: true, missing: [] };

/** A project as `factory init` leaves it: it declares no playbook. */
export const WITHOUT_PLAYBOOKS: Readiness = {
  ready: false,
  missing: ["planning", "building", "verification", "publishing"].map(
    (phase) => `no playbook declared for ${phase}; set \`playbook\` under [${phase}] in the config`,
  ),
};

/** The fake of the test running: a new one for each test, on its sample board. */
let current: FakeFactory = createFakeFactory();

/** The fake the app runs on in the tests. */
export function theFake(): FakeFactory {
  return current;
}

/** Starts the next test on a new fake, with nothing refused. */
export function startNewFake(): void {
  current = createFakeFactory();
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
