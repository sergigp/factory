import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import { boardTask, theFake } from "../test-support/fake-board";
import { renderInApp } from "../test-support/render-in-app";
import { ChecksPanel } from "./ChecksPanel";

/** The fake runs the checks for a second and a half. */
const CHECKS = { timeout: 5000 };

it("should say why the task stopped, without running the checks", async () => {
  renderInApp(<ChecksPanel task={await boardTask("shell-completions")} onDone={() => {}} />);

  expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent("Building stopped: round cap reached in building; gate failed: lint");
  expect(screen.getByText("The last attempt failed: lint.")).toBeInTheDocument();
  expect(screen.getByText(/^Runs the build, the tests and the lint/)).toBeInTheDocument();
  expect(screen.queryByRole("table")).not.toBeInTheDocument();
});

it("should run the checks when asked and show what failed", async () => {
  const user = userEvent.setup();
  renderInApp(<ChecksPanel task={await boardTask("shell-completions")} onDone={() => {}} />);

  await user.click(screen.getByRole("button", { name: "Run the checks now" }));

  expect(screen.getByRole("status")).toHaveTextContent("Running the checks in the worktree…");
  expect(screen.getByRole("button", { name: "Run checks again" })).toBeDisabled();
  const table = await screen.findByRole("table", {}, CHECKS);
  expect(within(table).getAllByRole("row").map((row) => row.textContent)).toEqual([
    "questions answeredPass",
    "work committedPass",
    "buildPass",
    "testPass",
    "lintFail",
  ]);
  expect(screen.getByLabelText("Output of lint")).toHaveTextContent("error: unused import: `clap_complete::Shell`");
  expect(screen.getByRole("status")).toHaveTextContent("Run just now in the worktree");
  expect(screen.getByRole("button", { name: "Run checks again" })).toBeEnabled();
});

it("should fail to run the checks if the factory refuses", async () => {
  theFake().refuse("gate", new Refusal("the task has no worktree"));
  const user = userEvent.setup();
  renderInApp(<ChecksPanel task={await boardTask("shell-completions")} onDone={() => {}} />);

  await user.click(screen.getByRole("button", { name: "Run the checks now" }));

  expect(await screen.findByText("the task has no worktree", {}, CHECKS)).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Run checks again" })).toBeEnabled();
});
