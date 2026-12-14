import { expect, it } from "vitest";
import { Refusal, type Question } from "../api/factory";
import { boardTask, startNewFake, TEST_NOW, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { addTask, approvePlan, sendAnswer, sendFeedback, startPlanning } from "./moves";

it("should add a task to the backlog", async () => {
  startNewFake({ projects: [aFakeProject([], { name: "dotfiles", repository: "~/dev/personal/dotfiles" })], clock: fakeClock(TEST_NOW) });

  const added = await addTask(theFake(), "dotfiles", "Add tags to bookmarks", false);

  expect([added.slug, added.phase]).toEqual(["add-tags-bookmarks", "backlog"]);
  expect(summary(await boardTask("add-tags-bookmarks", "dotfiles"))).toEqual("backlog waits on human");
});

it("should fail to add if the factory refuses", async () => {
  startNewFake({ projects: [aFakeProject()], clock: fakeClock(TEST_NOW), failing: { add: new Refusal("project 'todo-cli' is paused") } });

  const refused = await addTask(theFake(), "todo-cli", "Anything", false).catch((error: unknown) => error);

  expect(refused).toEqual(new Refusal("project 'todo-cli' is paused"));
});

it("should start planning a backlog task", async () => {
  startNewFake({ projects: [aFakeProject([aFakeTask({ slug: "archive-done-todos", phase: "backlog" })])], clock: fakeClock(TEST_NOW) });

  await startPlanning(theFake(), "todo-cli", "archive-done-todos");

  expect(summary(await boardTask("archive-done-todos"))).toEqual("planning agent running");
});

it("should approve a plan and start building", async () => {
  startNewFake({ projects: [aFakeProject([aPlannedTask("add-due-dates")])], clock: fakeClock(TEST_NOW) });

  await approvePlan(theFake(), "todo-cli", "add-due-dates");

  expect(summary(await boardTask("add-due-dates"))).toEqual("building agent running");
});

it("should send a plan back to planning with feedback", async () => {
  startNewFake({ projects: [aFakeProject([aPlannedTask("add-due-dates")])], clock: fakeClock(TEST_NOW) });

  await sendFeedback(theFake(), "todo-cli", "add-due-dates", "Use chrono, not time.");

  expect(summary(await boardTask("add-due-dates"))).toEqual("planning agent running");
});

it("should answer a blocked task and resume it", async () => {
  const blocked = aFakeTask(
    { slug: "config-file-support", phase: "planning", blocked: "the planner has questions", plan: "openspec/changes/config-file-support" },
    { asked: true, questions: [anOpenQuestion("Q2")] },
  );
  startNewFake({ projects: [aFakeProject([blocked])], clock: fakeClock(TEST_NOW) });

  await sendAnswer(theFake(), "todo-cli", "config-file-support", { questions: { Q2: "b" }, findings: {}, comment: "" });

  expect(summary(await boardTask("config-file-support"))).toEqual("planning agent running");
});

it("should fail to approve a plan of a task that has none", async () => {
  startNewFake({ projects: [aFakeProject([aFakeTask({ slug: "archive-done-todos", phase: "backlog" })])], clock: fakeClock(TEST_NOW) });

  const refused = await approvePlan(theFake(), "todo-cli", "archive-done-todos").catch((error: unknown) => error);

  expect(refused).toEqual(new Refusal("cannot build a task in backlog"));
});

function summary(task: { phase: string; waits_on: string; agent_running: boolean }): string {
  return `${task.phase} ${task.agent_running ? "agent running" : `waits on ${task.waits_on}`}`;
}

/** A task whose plan waits for the human's verdict. */
function aPlannedTask(slug: string) {
  return aFakeTask({ slug, phase: "ready-to-build", plan: `openspec/changes/${slug}` }, { asked: true });
}

function anOpenQuestion(id: string): Question {
  return {
    id,
    phase: "planning",
    question: "Where should the config file live?",
    context: undefined,
    options: [
      { key: "a", text: "~/.todo.toml" },
      { key: "b", text: "~/.config/todo/config.toml" },
    ],
    recommendation: "b",
    status: "open",
    answer: undefined,
  };
}
