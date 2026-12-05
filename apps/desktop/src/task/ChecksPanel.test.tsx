import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type AgentSession, type Outcome } from "../api/factory";
import { boardTask, theFake } from "../test-support/fake-board";
import { renderInApp } from "../test-support/render-in-app";
import { ChecksPanel, Sessions } from "./ChecksPanel";

/** The fake runs the checks for a second and a half. */
const CHECKS = { timeout: 5000 };

it("should say why the task stopped, without running the checks", async () => {
  renderInApp(<ChecksPanel task={await boardTask("shell-completions")} onDone={() => {}} />);

  expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent("Building stopped: building failed its checks 3 times");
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

it("should list the agent sessions, the latest first, each with its log", async () => {
  const sessions: AgentSession[] = [
    { at: "2026-11-28T10:00:00Z", phase: "planning", log: "logs/a.jsonl", ended: null, seconds: null, outcome: null, usage: null },
    { at: "2026-11-29T10:00:00Z", phase: "building", log: "logs/b.jsonl", ended: "the agent ended", seconds: 75, outcome: "done", usage: null },
  ];
  const user = userEvent.setup();
  const { asked } = renderInApp(<Sessions slug="shell-completions" sessions={sessions} running={false} />);

  const rows = within(screen.getByRole("heading", { name: "Agent sessions" }).closest("section")!).getAllByRole("listitem");
  await user.click(within(rows[1]!).getByRole("button", { name: "Open log" }));

  expect(rows.map((row) => row.querySelector(".grow")?.textContent)).toEqual(["Building · reported done", "Planning · Failed: no end recorded"]);
  expect(asked.dialogs).toEqual([{ name: "log", slug: "shell-completions", log: "logs/a.jsonl" }]);
});

it("should show each session's outcome", async () => {
  const session = (log: string, outcome: Outcome | null): AgentSession => ({
    at: "2026-11-29T10:00:00Z",
    phase: "planning",
    log,
    ended: "the agent ended",
    seconds: 75,
    outcome,
    usage: null,
  });
  const sessions = [session("logs/a.jsonl", null), session("logs/b.jsonl", "needs-human"), session("logs/c.jsonl", "plan-gap"), session("logs/d.jsonl", "done")];

  renderInApp(<Sessions slug="shell-completions" sessions={sessions} running={false} />);

  const rows = within(screen.getByRole("heading", { name: "Agent sessions" }).closest("section")!).getAllByRole("listitem");
  expect(rows.map((row) => row.querySelector(".grow")?.textContent)).toEqual([
    "Planning · reported done",
    "Planning · reported a gap in the plan",
    "Planning · stopped for you",
    "Planning · Failed: ended without reporting an outcome",
  ]);
});

it("should read the newest session without an end as running while an agent runs", () => {
  const sessions: AgentSession[] = [
    { at: "2026-11-28T10:00:00Z", phase: "planning", log: "logs/a.jsonl", ended: null, seconds: null, outcome: null, usage: null },
    { at: "2026-11-29T10:00:00Z", phase: "building", log: "logs/b.jsonl", ended: null, seconds: null, outcome: null, usage: null },
  ];

  renderInApp(<Sessions slug="shell-completions" sessions={sessions} running />);

  const rows = within(screen.getByRole("heading", { name: "Agent sessions" }).closest("section")!).getAllByRole("listitem");
  expect(rows.map((row) => row.querySelector(".grow")?.textContent)).toEqual(["Building · running", "Planning · Failed: no end recorded"]);
});

it("should say a session that reported nothing failed", () => {
  const sessions: AgentSession[] = [
    { at: "2026-12-04T14:50:54Z", phase: "building", log: "logs/a.jsonl", ended: "the agent exited with status 1", seconds: 75, outcome: null, usage: null },
    { at: "2026-12-04T15:10:00Z", phase: "building", log: "logs/b.jsonl", ended: "the agent ended", seconds: 75, outcome: "done", usage: null },
  ];

  renderInApp(<Sessions slug="shell-completions" sessions={sessions} running={false} />);

  const rows = within(screen.getByRole("heading", { name: "Agent sessions" }).closest("section")!).getAllByRole("listitem");
  expect(rows.map((row) => [row.querySelector(".grow")?.textContent, row.querySelector(".grow")?.classList.contains("tone-danger")])).toEqual([
    ["Building · reported done", false],
    ["Building · Failed: exited with status 1", true],
  ]);
});
