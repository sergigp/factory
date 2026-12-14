import { screen, within } from "@testing-library/react";
import { beforeEach, expect, it } from "vitest";
import { Refusal, type Finding, type HistoryEntry } from "../api/factory";
import type { FakeTask } from "../api/fake-task";
import { TEST_NOW, boardTask, startNewFake, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { openTask, renderApp } from "../test-support/render-app";

const PRIORITY = "Give each todo a priority and sort by it.";

beforeEach(() => {
  startNewFake({ projects: [aFakeProject([aTaskWithFindingsToDecide()])], clock: fakeClock(TEST_NOW) });
});

it("should show the findings to decide, with the recommendations chosen", async () => {
  const user = await renderApp();

  await openTask(user, PRIORITY);

  expect(screen.getByRole("heading", { level: 1, name: "2 findings need your decision" })).toBeInTheDocument();
  expect(decisions()).toEqual([
    ["F2 · Two todos with the same priority change order between runs", "Fix it · recommended"],
    ["F4 · The flag is --priority, the plan says --prio", "The scope must change, plan again · recommended"],
  ]);
  expect(within(finding("F2")).getByText(/^At stake:/).closest("p")).toHaveTextContent(
    "At stake: Left as it is, the list looks shuffled each time. Fixing it adds a second sort key, which the plan does not mention.",
  );
  expect(screen.getByRole("button", { name: "Send decisions, plan again" })).toBeInTheDocument();
  expect(screen.getByText("A plan change sends the task back to Planning.")).toBeInTheDocument();
});

it("should show the findings already settled", async () => {
  const user = await renderApp();

  await openTask(user, PRIORITY);

  const settled = screen.getByRole("list", { name: "Already settled" });
  expect(within(settled).getAllByRole("listitem").map((finding) => finding.textContent)).toEqual([
    "F1MediumFixedTestsNo test for an empty listtests/sort.rs:8",
    "F3LowFixedConventionsPublic field should be a methodsrc/todo.rs:12",
    "F5LowLeftConventionsMagic number for column widthsrc/cli/list.rs:30",
  ]);
});

it("should show a finding of a status the app does not know as settled, with nothing to decide on it", async () => {
  const odd: Finding = { id: "F6", severity: "unknown", category: "unknown", location: "src/a.rs:1", summary: "Something new", status: "unknown", risk: undefined, recommendation: undefined };
  startNewFake({ projects: [aFakeProject([{ ...aTaskWithFindingsToDecide(), findings: [...FINDINGS, odd] }])], clock: fakeClock(TEST_NOW) });
  const user = await renderApp();

  await openTask(user, PRIORITY);

  const settled = screen.getByRole("list", { name: "Already settled" });
  expect([decisions().map(([summary]) => summary), within(settled).getAllByRole("listitem").at(-1)?.textContent]).toEqual([
    ["F2 · Two todos with the same priority change order between runs", "F4 · The flag is --priority, the plan says --prio"],
    "F6UnknownUnknownUnknownSomething newsrc/a.rs:1",
  ]);
});

it("should send the decisions and resume verification", async () => {
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await user.click(within(finding("F4")).getByRole("radio", { name: "Leave it" }));
  await user.type(screen.getByLabelText("Anything else for the agent? (optional)"), "Sort by id second");
  await user.click(screen.getByRole("button", { name: "Send decisions, resume verification" }));

  expect(await screen.findByText("Decisions sent. An agent resumed verification.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "priority-levels");
  expect(detail.findings.map((each) => `${each.id}=${each.status}`)).toEqual(["F1=fixed", "F2=to-fix", "F3=fixed", "F4=left", "F5=left"]);
  expect([detail.task.phase, detail.task.agent_running, [...detail.history].reverse().find((entry) => entry.event === "answered")?.note]).toEqual([
    "verification",
    true,
    "F2=fix, F4=leave; Sort by id second",
  ]);
});

it("should send the task back to planning if the plan must change", async () => {
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await user.click(screen.getByRole("button", { name: "Send decisions, plan again" }));

  expect(await screen.findByText("Decisions sent. The task is back in Planning.")).toHaveRole("status");
  expect((await boardTask("priority-levels")).phase).toEqual("planning");
});

it("should offer amend plan and preselect it when recommended", async () => {
  startNewFake({ projects: [aFakeProject([aTaskRecommendingAmend()])], clock: fakeClock(TEST_NOW) });
  const user = await renderApp();

  await openTask(user, PRIORITY);

  expect(decisions()).toEqual([
    ["F2 · Two todos with the same priority change order between runs", "Fix it · recommended"],
    ["F4 · The flag is --priority, the plan says --prio", "Amend plan · recommended"],
  ]);
  expect(screen.getByRole("button", { name: "Send decisions, resume verification" })).toBeInTheDocument();
});

it("should send an amend and resume verification", async () => {
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await user.click(within(finding("F2")).getByRole("radio", { name: "Amend plan" }));
  await user.click(within(finding("F4")).getByRole("radio", { name: "Leave it" }));
  await user.click(screen.getByRole("button", { name: "Send decisions, resume verification" }));

  expect(await screen.findByText("Decisions sent. An agent resumed verification.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "priority-levels");
  expect([detail.task.phase, [...detail.history].reverse().find((entry) => entry.event === "answered")?.note]).toEqual(["verification", "F2=amend, F4=leave"]);
});

it("should show a finding to amend as settled with its own status", async () => {
  const amending: Finding = { id: "F6", severity: "low", category: "plan", location: "src/a.rs:1", summary: "Another name", status: "to-amend", risk: undefined, recommendation: undefined };
  startNewFake({ projects: [aFakeProject([{ ...aTaskWithFindingsToDecide(), findings: [...FINDINGS, amending] }])], clock: fakeClock(TEST_NOW) });
  const user = await renderApp();

  await openTask(user, PRIORITY);

  const settled = screen.getByRole("list", { name: "Already settled" });
  expect(within(settled).getAllByRole("listitem").at(-1)?.textContent).toEqual("F6LowPlan to amendPlanAnother namesrc/a.rs:1");
});

it("should fail to send the decisions if the factory refuses, and stay on them", async () => {
  theFake().refuse("answer", new Refusal("task is not blocked"));
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await user.click(screen.getByRole("button", { name: "Send decisions, plan again" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("task is not blocked");
  expect(screen.getByRole("button", { name: "Send decisions, plan again" })).toBeEnabled();
  expect((await boardTask("priority-levels")).findings_awaiting_decision).toEqual(2);
});

/** A task whose verification raised five findings, two of them to decide. */
function aTaskWithFindingsToDecide(): FakeTask {
  return aFakeTask(
    { slug: "priority-levels", description: PRIORITY, phase: "verification", blocked: "2 findings need a decision", worktree: "~/.factory/worktrees/priority-levels" },
    { asked: true, audited: true, findings: FINDINGS, history: [CREATED] },
  );
}

function aTaskRecommendingAmend(): FakeTask {
  const task = aTaskWithFindingsToDecide();
  return { ...task, findings: task.findings.map((each) => (each.id === "F4" ? { ...each, recommendation: "amend" } : each)) };
}

const FINDINGS: Finding[] = [
  { id: "F1", severity: "medium", category: "tests", location: "tests/sort.rs:8", summary: "No test for an empty list", status: "fixed", risk: undefined, recommendation: undefined },
  {
    id: "F2",
    severity: "high",
    category: "correctness",
    location: "src/todo.rs:42",
    summary: "Two todos with the same priority change order between runs",
    status: "needs-decision",
    risk: "Left as it is, the list looks shuffled each time. Fixing it adds a second sort key, which the plan does not mention.",
    recommendation: "fix",
  },
  { id: "F3", severity: "low", category: "conventions", location: "src/todo.rs:12", summary: "Public field should be a method", status: "fixed", risk: undefined, recommendation: undefined },
  {
    id: "F4",
    severity: "medium",
    category: "plan",
    location: "src/cli/add.rs:17",
    summary: "The flag is --priority, the plan says --prio",
    status: "needs-decision",
    risk: "The code follows the name the repo uses elsewhere. Fixing it would make this flag the odd one out.",
    recommendation: "plan",
  },
  { id: "F5", severity: "low", category: "conventions", location: "src/cli/list.rs:30", summary: "Magic number for column width", status: "left", risk: undefined, recommendation: undefined },
];

function finding(id: string): HTMLElement {
  return screen.getAllByRole("group").find((group) => group.querySelector("legend")?.textContent?.startsWith(id)) ?? document.body;
}

function decisions(): [string, string][] {
  return screen
    .getAllByRole("group")
    .map((group) => [
      group.querySelector("legend")?.textContent ?? "",
      within(group).getByRole("radio", { checked: true }).closest("label")?.textContent ?? "",
    ]);
}

const CREATED: HistoryEntry = { at: "2026-12-08T10:00:00.000Z", event: "created", from: "backlog", to: "backlog", note: undefined };
