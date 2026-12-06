import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import type { UserEvent } from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import { boardProject, boardTask, theFake } from "../test-support/fake-board";
import { renderApp } from "../test-support/render-app";

it("should offer to add only once there is a description", async () => {
  const user = await renderApp();

  await user.click(screen.getByRole("button", { name: "New task" }));
  const before = addButtons().map((button) => button.hasAttribute("disabled"));
  await user.type(screen.getByLabelText("What do you want?"), "   ");
  const blank = addButtons().map((button) => button.hasAttribute("disabled"));
  await user.type(screen.getByLabelText("What do you want?"), "Archive old todos");

  expect([before, blank, addButtons().map((button) => button.hasAttribute("disabled"))]).toEqual([
    [true, true],
    [true, true],
    [false, false],
  ]);
  expect(screen.getByRole("dialog", { name: "New task" })).toHaveTextContent("In todo-cli");
});

it("should add a task to the backlog", async () => {
  const user = await renderApp();

  await describeTask(user, "Archive todos older than a year", "");
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(await within(screen.getByRole("region", { name: "Not started" })).findByRole("button", { name: /^#\d+ Archive todos older than a year$/ })).toBeInTheDocument();
  expect((await boardTask("archive-todos-older-than-year")).phase).toEqual("backlog");
});

it("should add a task under its short name and start planning it", async () => {
  const user = await renderApp();

  await describeTask(user, "Archive todos older than a year", "archive-old");
  await user.click(screen.getByRole("button", { name: "Add and start planning" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect((await boardTask("archive-old")).phase).toEqual("planning");
});

it("should keep the dialog busy while the task is added", async () => {
  const user = await renderApp();

  await describeTask(user, "Archive todos older than a year", "");
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  expect(addButtons().map((button) => button.hasAttribute("disabled"))).toEqual([true, true]);
  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
});

it("should fail to add if the short name is taken, in the app's words", async () => {
  const user = await renderApp();

  await describeTask(user, "Due dates again", "add-due-dates");
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  const alert = await within(screen.getByRole("dialog")).findByRole("alert");
  expect(alert).toHaveTextContent("A task with that short name already exists. Pick another name.");
  expect(addButtons().map((button) => button.hasAttribute("disabled"))).toEqual([false, false]);
});

it("should fail to add if the factory refuses the short name, in its words", async () => {
  const user = await renderApp();

  await describeTask(user, "Archive", "Not A Name");
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  const alert = await within(screen.getByRole("dialog")).findByRole("alert");
  expect(alert).toHaveTextContent("'Not A Name' is not a valid task name: use lowercase letters, digits and dashes");
});

it("should say the task was added and offer to start planning if planning is refused", async () => {
  theFake().refuse("plan", new Refusal("project 'todo-cli' is paused"));
  const user = await renderApp();

  await describeTask(user, "Archive todos older than a year", "archive-old");
  await user.click(screen.getByRole("button", { name: "Add and start planning" }));

  const dialog = screen.getByRole("dialog", { name: "New task" });
  expect(await within(dialog).findByRole("alert")).toHaveTextContent("project 'todo-cli' is paused");
  expect(dialog).toHaveTextContent("Added to the backlog as archive-old. Planning did not start.");
  expect(within(dialog).getAllByRole("button").map((button) => button.textContent)).toEqual(["Copy", "Dismiss", "Close", "Start planning"]);
  expect([screen.getByLabelText("What do you want?"), screen.getByLabelText("Short name (optional)")].map((field) => field.hasAttribute("readonly"))).toEqual([true, true]);
  expect((await boardTask("archive-old")).phase).toEqual("backlog");
});

it("should only start planning the task added when asked again", async () => {
  const user = await addWithPlanningRefused();
  theFake().allow("plan");

  await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Start planning" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect((await boardProject("todo-cli")).tasks.filter((task) => task.description === "Archive todos older than a year").map((task) => [task.slug, task.phase])).toEqual([["archive-old", "planning"]]);
});

it("should stay added if starting its planning is refused again", async () => {
  const user = await addWithPlanningRefused();
  theFake().refuse("plan", new Refusal("the scheduler is paused"));

  await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Start planning" }));

  const dialog = screen.getByRole("dialog", { name: "New task" });
  await waitFor(() => expect(within(dialog).getByRole("alert")).toHaveTextContent("the scheduler is paused"));
  expect(dialog).toHaveTextContent("Added to the backlog as archive-old. Planning did not start.");
  expect((await boardTask("archive-old")).phase).toEqual("backlog");
});

it("should close and keep the task in the backlog after planning was refused", async () => {
  const user = await addWithPlanningRefused();

  await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Close" }));

  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  expect((await boardTask("archive-old")).phase).toEqual("backlog");
});

it("should start planning the task added, not add it again, on Enter", async () => {
  const user = await addWithPlanningRefused();
  theFake().allow("plan");

  await user.type(screen.getByLabelText("Short name (optional)"), "{Enter}");

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect((await boardProject("todo-cli")).tasks.filter((task) => task.description === "Archive todos older than a year").map((task) => [task.slug, task.phase])).toEqual([["archive-old", "planning"]]);
});

it("should keep the dialog busy while planning the task added starts", async () => {
  const user = await addWithPlanningRefused();
  theFake().allow("plan");
  const start = within(screen.getByRole("dialog")).getByRole("button", { name: "Start planning" });

  await user.click(start);

  expect(start).toBeDisabled();
  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
});

it("should add a task with the images picked", async () => {
  const user = await renderApp();
  await describeTask(user, "The list overflows on narrow terminals", "overflow");

  await user.upload(screen.getByLabelText("Add images"), [image("bug.png", "image/png"), image("mockup.jpg", "image/jpeg")]);
  const thumbnails = thumbnailNames();
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect([thumbnails, await attachedNames("overflow")]).toEqual([
    ["bug.png", "mockup.jpg"],
    ["01-bug.png", "02-mockup.jpg"],
  ]);
});

it("should take an image pasted into the description", async () => {
  const user = await renderApp();
  await describeTask(user, "The list overflows", "");

  fireEvent.paste(screen.getByLabelText("What do you want?"), { clipboardData: carrying(image("screenshot.png", "image/png")) });

  expect([thumbnailNames(), screen.getByLabelText("What do you want?")]).toEqual([["screenshot.png"], expect.objectContaining({ value: "The list overflows" })]);
});

it("should take an image dropped on the description", async () => {
  const user = await renderApp();
  await describeTask(user, "The list overflows", "overflow");

  fireEvent.drop(screen.getByLabelText("What do you want?"), { dataTransfer: carrying(image("screenshot.png", "image/png")) });
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(await attachedNames("overflow")).toEqual(["01-screenshot.png"]);
});

it("should drop an image removed before adding", async () => {
  const user = await renderApp();
  await describeTask(user, "The list overflows", "overflow");

  await user.upload(screen.getByLabelText("Add images"), [image("bug.png", "image/png"), image("mockup.jpg", "image/jpeg")]);
  await user.click(screen.getByRole("button", { name: "Remove bug.png" }));
  const thumbnails = thumbnailNames();
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect([thumbnails, await attachedNames("overflow")]).toEqual([["mockup.jpg"], ["01-mockup.jpg"]]);
});

it("should say why a file is not taken", async () => {
  const user = await renderApp();
  await describeTask(user, "The list overflows", "overflow");

  fireEvent.drop(screen.getByLabelText("What do you want?"), { dataTransfer: carrying(image("notes.pdf", "application/pdf")) });
  const shown = [within(screen.getByRole("dialog")).queryByText("notes.pdf is not a PNG, JPEG, GIF or WebP image"), thumbnailNames()];
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect([shown, await attachedNames("overflow")]).toEqual([[expect.any(HTMLElement), []], []]);
});

it("should keep the task added and not plan it if an image is refused", async () => {
  theFake().refuse("attach", new Refusal("cannot attach images to a task in planning"));
  const user = await renderApp();
  await describeTask(user, "Archive todos older than a year", "archive-old");

  await user.upload(screen.getByLabelText("Add images"), image("bug.png", "image/png"));
  await user.click(screen.getByRole("button", { name: "Add and start planning" }));

  const dialog = screen.getByRole("dialog", { name: "New task" });
  expect(await within(dialog).findByRole("alert")).toHaveTextContent("cannot attach images to a task in planning");
  expect(dialog).toHaveTextContent("Added to the backlog as archive-old. Not every image was attached.");
  expect(within(dialog).getAllByRole("button").map((button) => button.textContent)).toEqual(["Copy", "Dismiss", "Close", "Start planning"]);
  expect((await boardTask("archive-old")).phase).toEqual("backlog");
});

it("should close without adding anything", async () => {
  const user = await renderApp();

  await describeTask(user, "Archive todos older than a year", "");
  await user.click(screen.getByRole("button", { name: "Cancel" }));

  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  expect(within(screen.getByRole("region", { name: "Not started" })).getAllByRole("listitem")).toHaveLength(2);
});

it("should close on Escape", async () => {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "New task" }));

  screen.getByRole("dialog").dispatchEvent(new Event("cancel", { cancelable: true }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
});

it("should close on a click outside its box", async () => {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "New task" }));

  await user.pointer({ keys: "[MouseLeft>]", target: screen.getByRole("dialog") });

  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
});

async function describeTask(user: UserEvent, description: string, slug: string): Promise<void> {
  await user.click(screen.getByRole("button", { name: "New task" }));
  await user.type(screen.getByLabelText("What do you want?"), description);
  if (slug !== "") {
    await user.type(screen.getByLabelText("Short name (optional)"), slug);
  }
}

/** Adds `archive-old` with "Add and start planning" while the factory
 * refuses to plan, once the refusal is shown. */
async function addWithPlanningRefused(): Promise<UserEvent> {
  theFake().refuse("plan", new Refusal("project 'todo-cli' is paused"));
  const user = await renderApp();
  await describeTask(user, "Archive todos older than a year", "archive-old");
  await user.click(screen.getByRole("button", { name: "Add and start planning" }));
  await within(screen.getByRole("dialog")).findByRole("alert");
  return user;
}

function image(name: string, type: string): File {
  return new File([new Uint8Array([1, 2, 3, 4])], name, { type });
}

/** The names of the images the dialog shows, in order. */
function thumbnailNames(): string[] {
  return within(screen.getByRole("dialog")).queryAllByRole("img").map((thumbnail) => thumbnail.getAttribute("alt") ?? "");
}

/** What a paste or a drop of these files carries, as a browser gives it. */
function carrying(...files: File[]): { items: { kind: string; type: string; getAsFile(): File }[]; files: File[]; types: string[] } {
  return { items: files.map((file) => ({ kind: "file", type: file.type, getAsFile: () => file })), files, types: ["Files"] };
}

async function attachedNames(slug: string): Promise<string[]> {
  return (await theFake().task("todo-cli", slug)).attachments.map((attachment) => attachment.name);
}

function addButtons(): HTMLElement[] {
  return [screen.getByRole("button", { name: "Add to backlog" }), screen.getByRole("button", { name: "Add and start planning" })];
}
