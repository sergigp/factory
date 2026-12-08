import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { Refusal } from "../api/factory";
import type { FakeTask } from "../api/fake-task";
import { AUTOSAVE_AFTER_MS } from "../app/use-autosave";
import { READY, TEST_NOW, startNewFake, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { renderInApp } from "../test-support/render-in-app";
import { TaskScreen } from "./TaskScreen";

const PROJECT = { name: "todo-cli", repository: "~/todo-cli", readiness: READY, tasks: [], error: undefined };

beforeEach(() => {
  startNewFake({ projects: [aFakeProject([aBacklogRequestWithImages(), aTaskInPlanning()])], clock: fakeClock(TEST_NOW) });
});

afterEach(() => {
  vi.useRealTimers();
});

it("should render the request with its images", async () => {
  const user = userEvent.setup();
  await open("share-a-list");

  await user.click(await screen.findByRole("button", { name: "Open 01-sketch.png" }));

  expect([
    screen.getByRole("heading", { name: "Why" }) !== null,
    screen.getByRole("button", { name: "Open 02-flow.png" }) !== null,
    screen.getByRole("dialog", { name: "01-sketch.png" }) !== null,
  ]).toEqual([true, true, true]);
});

it("should copy the request", async () => {
  const user = userEvent.setup();
  const asked = await open("share-a-list");

  await user.click(screen.getByRole("button", { name: "Copy" }));

  await waitFor(() => expect(asked.notices).toEqual(["Request copied."]));
  expect(await navigator.clipboard.readText()).toMatch(/^## Why/);
});

it("should not offer edit past the backlog", async () => {
  await open("config-file-support");

  expect(screen.queryByRole("button", { name: "Edit" })).not.toBeInTheDocument();
});

it("should preview the request as it is typed", async () => {
  const user = userEvent.setup();
  await open("share-a-list");

  await user.click(screen.getByRole("button", { name: "Edit" }));
  await user.clear(screen.getByRole("textbox", { name: "Markdown" }));
  await user.type(screen.getByRole("textbox", { name: "Markdown" }), "## Not now");

  expect(within(screen.getByRole("region", { name: "Preview" })).getByRole("heading", { name: "Not now" })).toBeInTheDocument();
});

it("should save the request two seconds after typing stops", async () => {
  await editing();

  type("Share it by link");
  await pass(AUTOSAVE_AFTER_MS + 500);

  expect([theFake().calls(), screen.getByRole("status").textContent]).toEqual([[{ verb: "edit", args: ["todo-cli", "share-a-list", "Share it by link"] }], "● Saved"]);
});

it("should save at once when going back to read", async () => {
  await editing();

  type("Share it by link");
  fireEvent.click(screen.getByRole("button", { name: "Read" }));

  expect(theFake().calls()).toEqual([{ verb: "edit", args: ["todo-cli", "share-a-list", "Share it by link"] }]);
});

it("should save before starting planning", async () => {
  await editing();

  type("Share it by link");
  fireEvent.click(screen.getByRole("button", { name: "Start planning" }));
  await pass(1000);

  expect(theFake().calls()).toEqual([{ verb: "edit", args: ["todo-cli", "share-a-list", "Share it by link"] }, { verb: "plan", args: ["todo-cli", "share-a-list"] }]);
});

it("should not save a blank request", async () => {
  await editing();

  type("  ");
  await pass(AUTOSAVE_AFTER_MS + 500);

  expect([theFake().calls(), screen.getByRole("status").textContent]).toEqual([[], "Unsaved changes"]);
});

it("should keep the text if saving is refused", async () => {
  theFake().refuse("edit", new Refusal("the task is locked"));
  const asked = await editing();

  type("Share it by link");
  await pass(AUTOSAVE_AFTER_MS + 500);

  expect([asked.refusals.length, screen.getByRole("status").textContent, screen.getByRole<HTMLTextAreaElement>("textbox", { name: "Markdown" }).value]).toEqual([
    1,
    "Unsaved changes",
    "Share it by link",
  ]);
});

it("should remove an image of the backlog request", async () => {
  const user = userEvent.setup();
  await open("share-a-list");
  await user.click(screen.getByRole("button", { name: "Edit" }));

  await user.click(screen.getByRole("button", { name: "Remove 01-sketch.png" }));

  await waitFor(() => expect(screen.queryByRole("button", { name: "Open 01-sketch.png" })).not.toBeInTheDocument());
  expect(theFake().calls()).toEqual([{ verb: "detach", args: ["todo-cli", "share-a-list", "01-sketch.png"] }]);
});

it("should add images to the backlog request", async () => {
  const user = userEvent.setup();
  await open("share-a-list");
  await user.click(screen.getByRole("button", { name: "Edit" }));

  await user.upload(screen.getByLabelText("Add images"), new File([new Uint8Array([137, 80, 78, 71])], "sketch.png", { type: "image/png" }));

  expect(await screen.findByRole("button", { name: "Open 03-sketch.png" })).toBeInTheDocument();
});

/** A task of the backlog whose request has a heading and two images. */
function aBacklogRequestWithImages(): FakeTask {
  const images = { "01-sketch.png": aPixel(), "02-flow.png": aPixel() };
  return aFakeTask(
    { slug: "share-a-list", title: "Share a list", description: "## Why\n\nA list should be shareable with someone else.\n\n- A `share` command\n- A read-only copy" },
    {
      attachments: Object.entries(images).map(([name, image]) => ({ name, media_type: "image/png", bytes: image.size, path: `~/.factory/tasks/share-a-list/attachments/${name}` })),
      images,
    },
  );
}

function aTaskInPlanning(): FakeTask {
  return aFakeTask({ slug: "config-file-support", phase: "planning", worktree: "~/.factory/worktrees/config-file-support" });
}

/** The bytes of a PNG image. */
function aPixel(): Blob {
  return new Blob([new Uint8Array([137, 80, 78, 71])], { type: "image/png" });
}

async function open(slug: string) {
  const { asked } = renderInApp(<TaskScreen slug={slug} projects={[]} project={PROJECT} onProject={() => {}} />);
  await screen.findByRole("heading", { name: "Your request" });
  return asked;
}

/** The backlog request being edited, on fake timers from then on. */
async function editing() {
  const asked = await open("share-a-list");
  fireEvent.click(screen.getByRole("button", { name: "Edit" }));
  vi.useFakeTimers();
  return asked;
}

function type(text: string): void {
  fireEvent.change(screen.getByRole("textbox", { name: "Markdown" }), { target: { value: text } });
}

async function pass(milliseconds: number): Promise<void> {
  await act(() => vi.advanceTimersByTimeAsync(milliseconds));
}
