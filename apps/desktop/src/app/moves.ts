import type { Answer, Attachment, Factory, Task, TaskDetail } from "../api/factory";
import { MAX_SUFFIX, slugWithSuffix, takenSlug } from "./task-slugs";

/** The human's moves, made in `factory`. Each one changes the task; when
 * that leaves the next move to an agent, the factory starts it by itself. */

/** Adds the task under its derived name, or the next free `<name>-<n>` when taken. */
export function addTask(factory: Factory, project: string, description: string): Promise<Task> {
  return factory.add(project, description, undefined).catch((error: unknown) => {
    const taken = takenSlug(error);
    if (taken === undefined) {
      throw error;
    }
    return addSuffixed(factory, project, description, taken, 2);
  });
}

export function startPlanning(factory: Factory, project: string, slug: string): Promise<void> {
  return factory.plan(project, slug);
}

export function approvePlan(factory: Factory, project: string, slug: string): Promise<void> {
  return factory.build(project, slug);
}

/** Attaches each image in order, stopping at the first refusal; answers what was stored. */
export async function attachImages(factory: Factory, project: string, slug: string, images: readonly File[]): Promise<Attachment[]> {
  const stored: Attachment[] = [];
  for (const image of images) {
    stored.push(await factory.attach(project, slug, image));
  }
  return stored;
}

export function editDescription(factory: Factory, project: string, slug: string, description: string): Promise<void> {
  return factory.edit(project, slug, description);
}

/** The images first: a refused one sends nothing more. */
export async function sendFeedback(factory: Factory, project: string, slug: string, text: string, images: File[] = []): Promise<void> {
  await attachImages(factory, project, slug, images);
  await factory.feedback(project, slug, text);
}

/** The images first: a refused one sends nothing more. */
export async function sendAnswer(factory: Factory, project: string, slug: string, answer: Answer, images: File[] = []): Promise<void> {
  await attachImages(factory, project, slug, images);
  await factory.answer(project, slug, answer);
}

/** The description and the images of a task that could be read, and whether any could not: an image gone is left out. */
export async function copyOfTask(factory: Factory, project: string, detail: TaskDetail): Promise<{ description: string; images: File[]; missed: boolean }> {
  const read = await Promise.all(
    detail.attachments.map((attachment) =>
      factory.attachment(project, detail.task.slug, attachment.name).then(
        (blob) => new File([blob], attachment.name, { type: attachment.media_type }),
        () => undefined,
      ),
    ),
  );
  const images = read.filter((image): image is File => image !== undefined);
  return { description: detail.task.description, images, missed: images.length < read.length };
}

function addSuffixed(factory: Factory, project: string, description: string, taken: string, n: number): Promise<Task> {
  return factory.add(project, description, slugWithSuffix(taken, n)).catch((error: unknown) => {
    if (takenSlug(error) === undefined || n >= MAX_SUFFIX) {
      throw error;
    }
    return addSuffixed(factory, project, description, taken, n + 1);
  });
}
