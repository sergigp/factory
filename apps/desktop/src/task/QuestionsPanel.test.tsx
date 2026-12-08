import { screen, within } from "@testing-library/react";
import { beforeEach, expect, it } from "vitest";
import { Refusal, type HistoryEntry, type Question } from "../api/factory";
import type { FakeTask } from "../api/fake-task";
import { TEST_NOW, boardTask, startNewFake, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { openTask, renderApp } from "../test-support/render-app";

const CONFIG = "Read defaults from a config file in the home directory.";

beforeEach(() => {
  startNewFake({ projects: [aFakeProject([aTaskWithOpenQuestions()])], clock: fakeClock(TEST_NOW) });
});

it("should ask the open questions, with the recommendations chosen", async () => {
  const user = await renderApp();

  await openTask(user, CONFIG);

  expect(screen.getAllByRole("group", { name: /^Q\d ·/ })).toHaveLength(3);
  expect(screen.getAllByRole("radio", { checked: true }).map((radio) => radio.closest("label")?.textContent)).toEqual([
    "TOML. No new dependency. · recommended",
    "The flag. The config only sets defaults. · recommended",
  ]);
  expect(screen.getByLabelText("Q4, your answer")).toHaveValue("Only the default sort order and the storage path.");
  expect(screen.getByRole("button", { name: "Send answers, resume planning" })).toBeEnabled();
});

it("should send the answers chosen and resume planning", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(screen.getByRole("radio", { name: /YAML/ }));
  await user.type(screen.getByLabelText("Q3, own answer"), "The flag, and warn");
  await user.clear(screen.getByLabelText("Q4, your answer"));
  await user.type(screen.getByLabelText("Q4, your answer"), "Only the sort order");
  await user.click(screen.getByRole("button", { name: "Add a note or image" }));
  await user.type(screen.getByLabelText("Anything else for the agent? (optional)"), "Keep it small");
  await user.click(screen.getByRole("button", { name: "Send answers, resume planning" }));

  expect(await screen.findByText("Answers sent. An agent resumed planning.")).toHaveRole("status");
  expect(screen.getByRole("button", { name: "New task" })).toBeInTheDocument();
  const detail = await theFake().task("todo-cli", "config-file-support");
  expect(detail.questions.map((question) => [question.id, question.status, question.answer])).toEqual([
    ["Q1", "answered", "a"],
    ["Q2", "answered", "b"],
    ["Q3", "answered", "The flag, and warn"],
    ["Q4", "answered", "Only the sort order"],
  ]);
  expect([...detail.history].reverse().find((entry) => entry.event === "answered")?.note).toEqual("Q2, Q3, Q4; Keep it small");
});

it("should send answers with the images picked", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(screen.getByRole("button", { name: "Add a note or image" }));
  await user.upload(screen.getByLabelText("Add images"), new File([new Uint8Array([137, 80, 78, 71])], "layout.png", { type: "image/png" }));
  await user.click(screen.getByRole("button", { name: "Send answers, resume planning" }));

  expect(await screen.findByText("Answers sent. An agent resumed planning.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "config-file-support");
  expect([detail.attachments.map((attachment) => attachment.name), detail.task.open_questions, detail.task.phase]).toEqual([
    ["01-layout.png"],
    0,
    "planning",
  ]);
});

it("should send the recommendations as they are", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(screen.getByRole("button", { name: "Send answers, resume planning" }));

  await screen.findByText("Answers sent. An agent resumed planning.");
  const detail = await theFake().task("todo-cli", "config-file-support");
  expect(detail.questions.map((question) => question.answer)).toEqual(["a", "a", "a", "Only the default sort order and the storage path."]);
});

it("should not send an own answer left empty", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(within(screen.getByRole("group", { name: /Which format/ })).getByRole("radio", { name: "Own answer" }));
  await user.clear(screen.getByLabelText("Q4, your answer"));

  expect(screen.getByRole("button", { name: "Send answers, resume planning" })).toBeDisabled();
  expect(screen.getByText("Write your own answer for Q2, Q4, or pick an option.")).toBeInTheDocument();
});

it("should choose the own answer when writing it", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(screen.getByLabelText("Q2, own answer"));

  expect(within(screen.getByRole("group", { name: /Which format/ })).getByRole("radio", { name: "Own answer" })).toBeChecked();
});

it("should fail to send the answers if the factory refuses, and stay on them", async () => {
  theFake().refuse("answer", new Refusal("task is not blocked"));
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(screen.getByRole("button", { name: "Send answers, resume planning" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("task is not blocked");
  expect(screen.getByRole("button", { name: "Send answers, resume planning" })).toBeEnabled();
  expect((await boardTask("config-file-support")).open_questions).toEqual(3);
});

/** A task whose planner asked Q1, answered, then Q2 to Q4, open. */
function aTaskWithOpenQuestions(): FakeTask {
  return aFakeTask(
    { slug: "config-file-support", description: CONFIG, phase: "planning", blocked: "the planner has questions", worktree: "~/.factory/worktrees/config-file-support" },
    { asked: true, questions: QUESTIONS, history: [CREATED] },
  );
}

const QUESTIONS: Question[] = [
  {
    id: "Q1",
    phase: "planning",
    question: "Where should the file live?",
    context: undefined,
    options: [
      { key: "a", text: "In ~/.config/todo/, following XDG." },
      { key: "b", text: "In ~/.todorc." },
    ],
    recommendation: "a",
    status: "answered",
    answer: "a",
  },
  {
    id: "Q2",
    phase: "planning",
    question: "Which format should the config file use?",
    context: "The repo already depends on a TOML parser for its storage file.",
    options: [
      { key: "a", text: "TOML. No new dependency." },
      { key: "b", text: "YAML. Adds one dependency." },
      { key: "c", text: "JSON. No comments in the file." },
    ],
    recommendation: "a",
    status: "open",
    answer: undefined,
  },
  {
    id: "Q3",
    phase: "planning",
    question: "What wins when a flag and the config file disagree?",
    context: "Decides whether the config holds defaults or hard settings.",
    options: [
      { key: "a", text: "The flag. The config only sets defaults." },
      { key: "b", text: "The config file." },
    ],
    recommendation: "a",
    status: "open",
    answer: undefined,
  },
  {
    id: "Q4",
    phase: "planning",
    question: "Which settings should the first version support?",
    context: "Open question. Sets the size of the first version.",
    options: [],
    recommendation: "Only the default sort order and the storage path.",
    status: "open",
    answer: undefined,
  },
];

const CREATED: HistoryEntry = { at: "2026-12-08T10:00:00.000Z", event: "created", from: "backlog", to: "backlog", note: undefined };
