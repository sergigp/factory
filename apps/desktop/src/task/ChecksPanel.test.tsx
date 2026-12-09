import { act, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import type { FakeTask } from "../api/fake-task";
import { fakeClock } from "../test-support/fake-clock";
import { TEST_NOW, boardTask, startNewFake, theFake } from "../test-support/fake-board";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { renderInApp } from "../test-support/render-in-app";
import { ChecksPanel } from "./ChecksPanel";

it("should say why the task stopped, without running the checks", async () => {
  startNewFake({ projects: [aFakeProject([aTaskStoppedByLint()])], clock: fakeClock(TEST_NOW) });
  renderInApp(<ChecksPanel task={await boardTask("shell-completions")} onDone={() => {}} />);

  expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent("Building stopped: round cap reached in building; gate failed: lint");
  expect(screen.getByText("The last attempt failed: lint.")).toBeInTheDocument();
  expect(screen.getByText(/^Runs the build, the tests and the lint/)).toBeInTheDocument();
  expect(screen.queryByRole("list", { name: "Checks" })).not.toBeInTheDocument();
});

it("should run the checks when asked and show what failed", async () => {
  startNewFake({ projects: [aFakeProject([aTaskStoppedByLint()])], clock: fakeClock(TEST_NOW) });
  const user = userEvent.setup();
  renderInApp(<ChecksPanel task={await boardTask("shell-completions")} onDone={() => {}} />);
  theFake().hold("gate");

  await user.click(screen.getByRole("button", { name: "Run the checks now" }));

  expect(screen.getByRole("status")).toHaveTextContent("Running the checks in the worktree…");
  expect(screen.getByRole("button", { name: "Run checks again" })).toBeDisabled();
  act(() => theFake().release("gate"));
  const checks = await screen.findByRole("list", { name: "Checks" });
  expect(within(checks).getAllByRole("listitem").map((item) => [within(item).getByRole("img").getAttribute("aria-label"), item.textContent?.slice(1)])).toEqual([
    ["Passed", "questions answered"],
    ["Passed", "work committed"],
    ["Passed", "build"],
    ["Passed", "test"],
    ["Failed", "lint"],
  ]);
  expect(screen.getByLabelText("Output of lint")).toHaveTextContent("error: unused import: `clap_complete::Shell`");
  expect(screen.getByRole("status")).toHaveTextContent("Run just now in the worktree");
  expect(screen.getByRole("button", { name: "Run checks again" })).toBeEnabled();
});

it("should fail to run the checks if the factory refuses", async () => {
  startNewFake({ projects: [aFakeProject([aTaskStoppedByLint()])], clock: fakeClock(TEST_NOW) });
  theFake().refuse("gate", new Refusal("the task has no worktree"));
  const user = userEvent.setup();
  renderInApp(<ChecksPanel task={await boardTask("shell-completions")} onDone={() => {}} />);

  await user.click(screen.getByRole("button", { name: "Run the checks now" }));

  expect(await screen.findByText("the task has no worktree")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Run checks again" })).toBeEnabled();
});

/** A task stopped in building because the lint failed its gate too many times. */
function aTaskStoppedByLint(): FakeTask {
  return aFakeTask({
    slug: "shell-completions",
    phase: "building",
    blocked: "round cap reached in building; gate failed: lint",
    failed_gates: 3,
    failed_checks: "lint",
    worktree: "~/.factory/worktrees/shell-completions",
  });
}
