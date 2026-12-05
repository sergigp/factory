import { screen, within } from "@testing-library/react";
import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import { boardTask, theFake } from "../test-support/fake-board";
import { openTask, renderApp } from "../test-support/render-app";

const CONFIG = "Read defaults from a config file in the home directory.";

it("should ask the open questions, with the recommendations chosen", async () => {
  const user = await renderApp();

  await openTask(user, CONFIG);

  expect(screen.getByRole("heading", { level: 1, name: "The agent has 3 questions" })).toBeInTheDocument();
  expect(screen.getAllByRole("radio", { checked: true }).map((radio) => radio.closest("label")?.textContent)).toEqual([
    "a) TOML. No new dependency. · recommended",
    "a) The flag. The config only sets defaults. · recommended",
  ]);
  expect(screen.getByLabelText("Q4, your answer")).toHaveValue("Only the default sort order and the storage path.");
  expect(screen.getByRole("button", { name: "Send answers, resume planning" })).toBeEnabled();
});

it("should show the questions answered earlier", async () => {
  const user = await renderApp();

  await openTask(user, CONFIG);

  const earlier = screen.getByRole("heading", { name: "Answered earlier · 1" }).closest("section");
  expect(earlier).toHaveTextContent("Q1Where should the file live?In ~/.config/todo/, following XDG.");
});

it("should send the answers chosen and resume planning", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(screen.getByRole("radio", { name: /YAML/ }));
  await user.type(screen.getByLabelText("Q3, own answer"), "The flag, and warn");
  await user.clear(screen.getByLabelText("Q4, your answer"));
  await user.type(screen.getByLabelText("Q4, your answer"), "Only the sort order");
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
