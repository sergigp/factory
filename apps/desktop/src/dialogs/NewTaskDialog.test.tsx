import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import type { UserEvent } from "@testing-library/user-event";
import { beforeEach, expect, it } from "vitest";
import { Refusal } from "../api/factory";
import type { FakeTask } from "../api/fake-task";
import { boardProject, boardTask, startNewFake, TEST_NOW, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { renderApp } from "../test-support/render-app";

/** Each test adds its tasks to todo-cli, which holds none, unless it says otherwise. */
beforeEach(() => {
  onBoardWith();
});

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

it("should not ask for a short name", async () => {
  const user = await renderApp();

  await user.click(screen.getByRole("button", { name: "New task" }));

  const dialog = screen.getByRole("dialog", { name: "New task" });
  expect(within(dialog).queryByLabelText(/Short name/)).not.toBeInTheDocument();
  expect(dialog).toHaveTextContent("Ctrl+↵ adds and plans");
});

it("should bold the selected text", async () => {
  const user = await renderApp();
  await describeTask(user, "Make it fast");
  descriptionBox().setSelectionRange(8, 12);

  await user.click(screen.getByRole("button", { name: "Bold" }));

  expect([descriptionBox().value, descriptionBox().selectionStart, descriptionBox().selectionEnd]).toEqual(["Make it **fast**", 10, 14]);
});

it("should preview the description as markdown with its images in place", async () => {
  const user = await renderApp();
  await describeTask(user, "## Why\nSee:\n");
  fireEvent.paste(descriptionBox(), { clipboardData: carrying(image("board.png", "image/png")) });

  await user.click(screen.getByRole("tab", { name: "Preview" }));

  const preview = screen.getByRole("tabpanel", { name: "Preview" });
  expect(within(preview).getByRole("heading", { name: "Why" })).toBeInTheDocument();
  await waitFor(() => expect(within(preview).getByRole("img", { name: "board" })).toHaveAttribute("src", expect.stringMatching(/^blob:/)));
  expect(within(preview).getByText("See:").compareDocumentPosition(within(preview).getByRole("img", { name: "board" })) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(["Heading", "Bold", "Italic", "List", "Code", "Link"].map((name) => screen.getByRole("button", { name }).hasAttribute("disabled"))).toEqual([true, true, true, true, true, true]);
});

it("should say there is nothing to preview if the description is blank", async () => {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "New task" }));

  await user.click(screen.getByRole("tab", { name: "Preview" }));

  expect(screen.getByRole("tabpanel", { name: "Preview" })).toHaveTextContent("Nothing to preview");
});

it("should add a task to the backlog", async () => {
  const user = await renderApp();

  await describeTask(user, "Archive todos older than a year");
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(await within(screen.getByRole("region", { name: "Not started" })).findByRole("button", { name: /^#\d+ Archive todos older than a year$/ })).toBeInTheDocument();
  const added = await theFake().task("todo-cli", "archive-todos-older-than-year");
  expect([added.task.phase, added.task.description, added.attachments, added.history.map((entry) => entry.event)]).toEqual(["backlog", "Archive todos older than a year", [], ["created"]]);
});

it("should add a task and start planning it", async () => {
  const user = await renderApp();

  await describeTask(user, "Archive todos older than a year");
  await user.click(screen.getByRole("button", { name: "Add and start planning" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect((await boardTask("archive-todos-older-than-year")).phase).toEqual("planning");
});

it("should attach images in the order the description references them and point the description at them", async () => {
  const user = await renderApp();
  await describeTask(user, "The list overflows");
  await user.upload(screen.getByLabelText("Add images"), [image("bug.png", "image/png"), image("mockup.png", "image/png")]);
  fireEvent.change(descriptionBox(), { target: { value: "The list overflows\n![mockup](mockup.png)\n![bug](bug.png)" } });

  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect([await attachedNames("list-overflows"), (await boardTask("list-overflows")).description]).toEqual([
    ["01-mockup.png", "02-bug.png"],
    "The list overflows\n![mockup](01-mockup.png)\n![bug](02-bug.png)",
  ]);
});

it("should name the task from its words, not its images", async () => {
  const user = await renderApp();
  await describeTask(user, "See the board:\n");
  fireEvent.paste(descriptionBox(), { clipboardData: carrying(image("image.png", "image/png")) });

  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect((await boardTask("see-board")).description).toEqual("See the board:\n![image](01-image.png)");
});

it("should name the task from its images if the description has nothing else", async () => {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "New task" }));
  fireEvent.paste(descriptionBox(), { clipboardData: carrying(image("image.png", "image/png")) });

  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect([await attachedNames("imageimagepng"), (await boardTask("imageimagepng")).description]).toEqual([["01-image.png"], "![image](01-image.png)"]);
});

it("should name the task from its images if the description has nothing else but markdown", async () => {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "New task" }));
  await user.type(descriptionBox(), "- ");
  fireEvent.paste(descriptionBox(), { clipboardData: carrying(image("image.png", "image/png")) });

  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect([await attachedNames("imageimagepng"), (await boardTask("imageimagepng")).description]).toEqual([["01-image.png"], "- \n![image](01-image.png)"]);
});

it("should keep the task added and not plan it if its description cannot be edited", async () => {
  theFake().refuse("edit", new Refusal("cannot edit a task in planning"));
  const user = await renderApp();
  await describeTask(user, "The list overflows");
  await user.upload(screen.getByLabelText("Add images"), image("bug.png", "image/png"));

  await user.click(screen.getByRole("button", { name: "Add and start planning" }));

  const dialog = screen.getByRole("dialog", { name: "New task" });
  expect(await within(dialog).findByRole("alert")).toHaveTextContent("cannot edit a task in planning");
  expect(dialog).toHaveTextContent("Added to the backlog as list-overflows. Its description does not point at its images.");
  expect(within(dialog).getByRole("button", { name: "Start planning" })).toBeEnabled();
  expect([(await boardTask("list-overflows")).phase, await attachedNames("list-overflows")]).toEqual(["backlog", ["01-bug.png"]]);
});

it("should add the task under the next free name if its name is taken", async () => {
  await theFake().add("todo-cli", "Sort by priority", undefined, false);
  const user = await renderApp();

  await describeTask(user, "Sort by priority");
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  expect((await boardTask("sort-priority-2")).description).toEqual("Sort by priority");
});

it("should add the task under the next name still free", async () => {
  await theFake().add("todo-cli", "Sort by priority", undefined, false);
  await theFake().add("todo-cli", "Sort by priority", "sort-priority-2", false);
  const user = await renderApp();

  await describeTask(user, "Sort by priority");
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect((await boardTask("sort-priority-3")).description).toEqual("Sort by priority");
});

it("should fail to add if the factory refuses it for another reason, in its words", async () => {
  theFake().refuse("add", new Refusal("project 'todo-cli' is not ready"));
  const user = await renderApp();

  await describeTask(user, "Sort by priority");
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  const dialog = screen.getByRole("dialog", { name: "New task" });
  expect(await within(dialog).findByRole("alert")).toHaveTextContent("project 'todo-cli' is not ready");
  expect(theFake().calls()).toEqual([{ verb: "add", args: ["todo-cli", "Sort by priority", undefined, false] }]);
});

it("should offer auto build unchecked", async () => {
  const user = await renderApp();

  await user.click(screen.getByRole("button", { name: "New task" }));

  expect(autoBuild()).not.toBeChecked();
  expect(screen.getByRole("dialog")).toHaveTextContent("Once the plan is ready, building starts without your approval.");
});

it("should add and plan a task that builds by itself", async () => {
  const user = await renderApp();
  await describeTask(user, "Sort by priority");

  await user.click(autoBuild());
  await user.click(screen.getByRole("button", { name: "Add and start planning" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(theFake().calls()).toEqual([
    { verb: "add", args: ["todo-cli", "Sort by priority", undefined, true] },
    { verb: "plan", args: ["todo-cli", "sort-priority"] },
  ]);
});

it("should add to the backlog a task that builds by itself", async () => {
  const user = await renderApp();
  await describeTask(user, "Sort by priority");

  await user.click(autoBuild());
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(theFake().calls()).toEqual([{ verb: "add", args: ["todo-cli", "Sort by priority", undefined, true] }]);
});

it("should add a task that waits for approval if auto build is unchecked", async () => {
  const user = await renderApp();
  await describeTask(user, "Sort by priority");

  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(theFake().calls()).toEqual([{ verb: "add", args: ["todo-cli", "Sort by priority", undefined, false] }]);
});

it("should lock auto build once planning is refused", async () => {
  theFake().refuse("plan", new Refusal("project 'todo-cli' is paused"));
  const user = await renderApp();
  await describeTask(user, "Sort by priority");

  await user.click(autoBuild());
  await user.click(screen.getByRole("button", { name: "Add and start planning" }));
  await within(screen.getByRole("dialog")).findByRole("alert");

  expect(autoBuild()).toBeChecked();
  expect(autoBuild()).toBeDisabled();
});

it("should keep the dialog busy while the task is added", async () => {
  const user = await renderApp();

  await describeTask(user, "Archive todos older than a year");
  theFake().hold("add");
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  expect(addButtons().map((button) => button.hasAttribute("disabled"))).toEqual([true, true]);
  act(() => theFake().release("add"));
  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
});

it("should say the task was added and offer to start planning if planning is refused", async () => {
  theFake().refuse("plan", new Refusal("project 'todo-cli' is paused"));
  const user = await renderApp();

  await describeTask(user, "Archive todos older than a year");
  await user.click(screen.getByRole("button", { name: "Add and start planning" }));

  const dialog = screen.getByRole("dialog", { name: "New task" });
  expect(await within(dialog).findByRole("alert")).toHaveTextContent("project 'todo-cli' is paused");
  expect(dialog).toHaveTextContent("Added to the backlog as archive-todos-older-than-year. Planning did not start.");
  expect(within(dialog).getAllByRole("button").filter((button) => !button.hasAttribute("disabled")).map((button) => button.textContent)).toEqual(["Copy", "Dismiss", "Close", "Start planning"]);
  expect(screen.getByLabelText("What do you want?")).toHaveAttribute("readonly");
  expect((await boardTask("archive-todos-older-than-year")).phase).toEqual("backlog");
});

it("should only start planning the task added when asked again", async () => {
  const user = await addWithPlanningRefused();
  theFake().allow("plan");

  await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Start planning" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect((await boardProject("todo-cli")).tasks.filter((task) => task.description === "Archive todos older than a year").map((task) => [task.slug, task.phase])).toEqual([["archive-todos-older-than-year", "planning"]]);
});

it("should stay added if starting its planning is refused again", async () => {
  const user = await addWithPlanningRefused();
  theFake().refuse("plan", new Refusal("the scheduler is paused"));

  await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Start planning" }));

  const dialog = screen.getByRole("dialog", { name: "New task" });
  await waitFor(() => expect(within(dialog).getByRole("alert")).toHaveTextContent("the scheduler is paused"));
  expect(dialog).toHaveTextContent("Added to the backlog as archive-todos-older-than-year. Planning did not start.");
  expect((await boardTask("archive-todos-older-than-year")).phase).toEqual("backlog");
});

it("should close and keep the task in the backlog after planning was refused", async () => {
  const user = await addWithPlanningRefused();

  await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Close" }));

  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  expect((await boardTask("archive-todos-older-than-year")).phase).toEqual("backlog");
});

it("should start planning the task added, not add it again, on Ctrl+Enter", async () => {
  const user = await addWithPlanningRefused();
  theFake().allow("plan");

  await user.click(descriptionBox());
  await user.keyboard("{Control>}{Enter}{/Control}");

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect((await boardProject("todo-cli")).tasks.filter((task) => task.description === "Archive todos older than a year").map((task) => [task.slug, task.phase])).toEqual([["archive-todos-older-than-year", "planning"]]);
});

it("should add and start planning on Ctrl+Enter", async () => {
  const user = await renderApp();
  await describeTask(user, "Archive todos older than a year");

  await user.keyboard("{Control>}{Enter}{/Control}");

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect((await boardTask("archive-todos-older-than-year")).phase).toEqual("planning");
});

it("should not add on Ctrl+Enter if the description is blank", async () => {
  const user = await renderApp();
  await describeTask(user, "   ");

  await user.keyboard("{Control>}{Enter}{/Control}");

  expect([theFake().calls(), screen.queryByRole("dialog", { name: "New task" })]).toEqual([[], expect.any(HTMLElement)]);
});

it("should keep the dialog busy while planning the task added starts", async () => {
  const user = await addWithPlanningRefused();
  theFake().allow("plan");
  const start = within(screen.getByRole("dialog")).getByRole("button", { name: "Start planning" });

  await user.click(start);

  expect(start).toBeDisabled();
  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
});

it("should write a pasted image into the description at the cursor", async () => {
  const user = await renderApp();
  await describeTask(user, "See the board:\n");

  fireEvent.paste(descriptionBox(), { clipboardData: carrying(image("image.png", "image/png")) });

  expect([descriptionBox().value, thumbnailNames()]).toEqual(["See the board:\n![image](image.png)\n", ["image.png"]]);
});

it("should give a second image of the same name a name of its own", async () => {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "New task" }));

  fireEvent.paste(descriptionBox(), { clipboardData: carrying(image("image.png", "image/png")) });
  fireEvent.paste(descriptionBox(), { clipboardData: carrying(image("image.png", "image/png")) });

  expect([descriptionBox().value, thumbnailNames()]).toEqual(["![image](image.png)\n![image-2](image-2.png)\n", ["image.png", "image-2.png"]]);
});

it("should write a dropped image into the description", async () => {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "New task" }));

  fireEvent.drop(descriptionBox(), { dataTransfer: carrying(image("My Mockup (v2).JPEG", "image/jpeg")) });

  expect(descriptionBox().value).toEqual("![my-mockup-v2](my-mockup-v2.jpg)\n");
});

it("should write an image picked with Add images at the end if the description was never focused", async () => {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "New task" }));

  await user.upload(screen.getByLabelText("Add images"), image("bug.png", "image/png"));

  expect(descriptionBox().value).toEqual("![bug](bug.png)\n");
});

it("should take an image and its reference out when removed", async () => {
  const user = await renderApp();
  await describeTask(user, "The list overflows\n");
  await user.upload(screen.getByLabelText("Add images"), image("bug.png", "image/png"));

  await user.click(screen.getByRole("button", { name: "Remove bug.png" }));

  expect([descriptionBox().value, thumbnailNames()]).toEqual(["The list overflows\n", []]);
});

it("should not show or attach an image whose reference was deleted", async () => {
  const user = await renderApp();
  await describeTask(user, "The list overflows");
  await user.upload(screen.getByLabelText("Add images"), image("bug.png", "image/png"));

  fireEvent.change(descriptionBox(), { target: { value: "The list overflows" } });
  const shown = thumbnailNames();
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect([shown, await attachedNames("list-overflows")]).toEqual([[], []]);
});

it("should say why a file is not taken", async () => {
  const user = await renderApp();
  await describeTask(user, "The list overflows");

  fireEvent.drop(screen.getByLabelText("What do you want?"), { dataTransfer: carrying(image("notes.pdf", "application/pdf")) });
  const shown = [within(screen.getByRole("dialog")).queryByText("notes.pdf is not a PNG, JPEG, GIF or WebP image"), thumbnailNames()];
  await user.click(screen.getByRole("button", { name: "Add to backlog" }));

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect([shown, await attachedNames("list-overflows")]).toEqual([[expect.any(HTMLElement), []], []]);
});

it("should keep the task added and not plan it if an image is refused", async () => {
  theFake().refuse("attach", new Refusal("cannot attach images to a task in planning"));
  const user = await renderApp();
  await describeTask(user, "Archive todos older than a whole calendar year");

  await user.upload(screen.getByLabelText("Add images"), image("bug.png", "image/png"));
  await user.click(screen.getByRole("button", { name: "Add and start planning" }));

  const dialog = screen.getByRole("dialog", { name: "New task" });
  expect(await within(dialog).findByRole("alert")).toHaveTextContent("cannot attach images to a task in planning");
  expect(dialog).toHaveTextContent("Added to the backlog as archive-todos-older-than-whole-calendar. Not every image was attached.");
  expect(within(dialog).getAllByRole("button").filter((button) => !button.hasAttribute("disabled")).map((button) => button.textContent)).toEqual(["Copy", "Dismiss", "Close", "Start planning"]);
  const added = await boardTask("archive-todos-older-than-whole-calendar");
  expect([added.phase, added.description]).toEqual(["backlog", "Archive todos older than a whole calendar year"]);
});

it("should close without adding anything", async () => {
  const backlog = [aFakeTask({ slug: "pin-todos", description: "Pin a todo." }), aFakeTask({ slug: "tag-todos", description: "Tag a todo." })];
  onBoardWith(...backlog);
  const user = await renderApp();

  await describeTask(user, "Archive todos older than a year");
  await user.click(screen.getByRole("button", { name: "Cancel" }));

  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  expect(within(screen.getByRole("region", { name: "Not started" })).getAllByRole("listitem")).toHaveLength(backlog.length);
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

/** A new fake at `TEST_NOW` whose project todo-cli holds only `tasks`. */
function onBoardWith(...tasks: FakeTask[]): void {
  startNewFake({ projects: [aFakeProject(tasks)], clock: fakeClock(TEST_NOW) });
}

function descriptionBox(): HTMLTextAreaElement {
  return screen.getByLabelText("What do you want?");
}

async function describeTask(user: UserEvent, description: string): Promise<void> {
  await user.click(screen.getByRole("button", { name: "New task" }));
  await user.type(screen.getByLabelText("What do you want?"), description);
}

function autoBuild(): HTMLElement {
  return screen.getByRole("checkbox", { name: "Auto build" });
}

/** Adds `archive-todos-older-than-year` with "Add and start planning" while the factory
 * refuses to plan, once the refusal is shown. */
async function addWithPlanningRefused(): Promise<UserEvent> {
  theFake().refuse("plan", new Refusal("project 'todo-cli' is paused"));
  const user = await renderApp();
  await describeTask(user, "Archive todos older than a year");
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
function carrying(...files: File[]): { items: { kind: string; type: string; getAsFile: () => File }[]; files: File[]; types: string[] } {
  return { items: files.map((file) => ({ kind: "file", type: file.type, getAsFile: () => file })), files, types: ["Files"] };
}

async function attachedNames(slug: string): Promise<string[]> {
  return (await theFake().task("todo-cli", slug)).attachments.map((attachment) => attachment.name);
}

function addButtons(): HTMLElement[] {
  return [screen.getByRole("button", { name: "Add to backlog" }), screen.getByRole("button", { name: "Add and start planning" })];
}
