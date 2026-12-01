import { factory } from "../api/current-factory";
import type { Answer, Task } from "../api/factory";

/** The human's moves. Each one changes the task and then starts the agents,
 * which is what `factory <verb>` followed by `factory run` does. */

export async function addTask(project: string, description: string, slug: string | null, start: boolean): Promise<Task> {
  const task = await factory.add(project, description, slug);
  if (start) {
    await startPlanning(project, task.slug);
  }
  return task;
}

export async function startPlanning(project: string, slug: string): Promise<void> {
  await factory.plan(project, slug);
  await factory.run(project, slug);
}

export async function approvePlan(project: string, slug: string): Promise<void> {
  await factory.build(project, slug);
  await factory.run(project, slug);
}

export async function sendFeedback(project: string, slug: string, text: string): Promise<void> {
  await factory.feedback(project, slug, text);
  await factory.run(project, slug);
}

export async function sendAnswer(project: string, slug: string, answer: Answer): Promise<void> {
  await factory.answer(project, slug, answer);
  await factory.run(project, slug);
}
