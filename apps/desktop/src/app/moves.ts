import { factory } from "../api/current-factory";
import type { Answer, Task } from "../api/factory";

/** The human's moves. Each one changes the task; when that leaves the next
 * move to an agent, the factory starts it by itself. */

export function addTask(project: string, description: string, slug: string | null): Promise<Task> {
  return factory.add(project, description, slug);
}

export function startPlanning(project: string, slug: string): Promise<void> {
  return factory.plan(project, slug);
}

export function approvePlan(project: string, slug: string): Promise<void> {
  return factory.build(project, slug);
}

/** Attaches each image in order, stopping at the first refusal. */
export async function attachImages(project: string, slug: string, images: File[]): Promise<void> {
  for (const image of images) {
    await factory.attach(project, slug, image);
  }
}

export function sendFeedback(project: string, slug: string, text: string, _images: File[] = []): Promise<void> {
  return factory.feedback(project, slug, text);
}

export function sendAnswer(project: string, slug: string, answer: Answer, _images: File[] = []): Promise<void> {
  return factory.answer(project, slug, answer);
}
