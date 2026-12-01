import { factory } from "../api/current-factory";
import type { Answer, Task } from "../api/factory";

/** The human's moves. Each one changes the task; when that leaves the next
 * move to an agent, the factory starts it by itself. */

export async function addTask(project: string, description: string, slug: string | null, start: boolean): Promise<Task> {
  const task = await factory.add(project, description, slug);
  if (start) {
    await startPlanning(project, task.slug);
  }
  return task;
}

export function startPlanning(project: string, slug: string): Promise<void> {
  return factory.plan(project, slug);
}

export function approvePlan(project: string, slug: string): Promise<void> {
  return factory.build(project, slug);
}

export function sendFeedback(project: string, slug: string, text: string): Promise<void> {
  return factory.feedback(project, slug, text);
}

export function sendAnswer(project: string, slug: string, answer: Answer): Promise<void> {
  return factory.answer(project, slug, answer);
}
