import { fakeFactory } from "../api/current-factory";
import type { ProjectBoard, Readiness, Task } from "../api/factory";
import type { FakeFactory } from "../api/fake-factory";

/** The readiness of a project that misses nothing. */
export const READY: Readiness = { ready: true, missing: [] };

/** A project as `factory init` leaves it: it declares no playbook. */
export const WITHOUT_PLAYBOOKS: Readiness = {
  ready: false,
  missing: ["planning", "building", "verification", "publishing"].map(
    (phase) => `no playbook declared for ${phase}; set \`playbook\` under [${phase}] in the config`,
  ),
};

/** The fake the app runs on in the tests. */
export function theFake(): FakeFactory {
  if (!fakeFactory) {
    throw new Error("the tests run on the fake factory: VITE_FACTORY=fake");
  }
  return fakeFactory;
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
