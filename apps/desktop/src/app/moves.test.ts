import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import { boardTask, theFake } from "../test-support/fake-board";
import { addTask, approvePlan, sendAnswer, sendFeedback, startPlanning } from "./moves";

it("should add a task to the backlog", async () => {
  const added = await addTask("dotfiles", "Add tags to bookmarks", null, false);

  expect([added.slug, added.phase]).toEqual(["add-tags-bookmarks", "backlog"]);
  expect(summary(await boardTask("add-tags-bookmarks", "dotfiles"))).toEqual("backlog waits on human");
});

it("should add a task under the name given", async () => {
  const added = await addTask("dotfiles", "Add tags to bookmarks", "tags", false);

  expect(added.slug).toEqual("tags");
});

it("should add a task and start planning it", async () => {
  const added = await addTask("dotfiles", "Add tags to bookmarks", null, true);

  expect(added.phase).toEqual("backlog");
  expect(summary(await boardTask("add-tags-bookmarks", "dotfiles"))).toEqual("planning agent running");
});

it("should fail to add if the factory refuses", async () => {
  const refused = await addTask("todo-cli", "Anything", "add-due-dates", true).catch((error: unknown) => error);

  expect(refused).toEqual(new Refusal("task 'add-due-dates' already exists", "already-exists"));
});

it("should keep a task added if starting its planning is refused", async () => {
  theFake().refuse("plan", new Refusal("the scheduler is paused"));

  const refused = await addTask("dotfiles", "Add tags", null, true).catch((error: unknown) => error);

  expect(refused).toEqual(new Refusal("the scheduler is paused"));
  expect(summary(await boardTask("add-tags", "dotfiles"))).toEqual("backlog waits on human");
});

it("should start planning a backlog task", async () => {
  await startPlanning("todo-cli", "archive-done-todos");

  expect(summary(await boardTask("archive-done-todos"))).toEqual("planning agent running");
});

it("should approve a plan and start building", async () => {
  await approvePlan("todo-cli", "add-due-dates");

  expect(summary(await boardTask("add-due-dates"))).toEqual("building agent running");
});

it("should send a plan back to planning with feedback", async () => {
  await sendFeedback("todo-cli", "add-due-dates", "Use chrono, not time.");

  expect(summary(await boardTask("add-due-dates"))).toEqual("planning agent running");
});

it("should answer a blocked task and resume it", async () => {
  await sendAnswer("todo-cli", "config-file-support", { questions: { Q2: "b" }, findings: {}, comment: "" });

  expect(summary(await boardTask("config-file-support"))).toEqual("planning agent running");
});

it("should fail to approve a plan of a task that has none", async () => {
  const refused = await approvePlan("todo-cli", "archive-done-todos").catch((error: unknown) => error);

  expect(refused).toEqual(new Refusal("cannot build a task in backlog"));
});

function summary(task: { phase: string; waits_on: string; agent_running: boolean }): string {
  return `${task.phase} ${task.agent_running ? "agent running" : `waits on ${task.waits_on}`}`;
}
