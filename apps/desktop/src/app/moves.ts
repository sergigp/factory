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

/** The images first: a refused one sends nothing more. */
export async function sendFeedback(project: string, slug: string, text: string, images: File[] = []): Promise<void> {
  await attachImages(project, slug, images);
  await factory.feedback(project, slug, text);
}

/** The images first: a refused one sends nothing more. */
export async function sendAnswer(project: string, slug: string, answer: Answer, images: File[] = []): Promise<void> {
  await attachImages(project, slug, images);
  await factory.answer(project, slug, answer);
}
