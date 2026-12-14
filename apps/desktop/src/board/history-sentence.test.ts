import { expect, it } from "vitest";
import type { HistoryEntry, Phase } from "../api/factory";
import { historySentence } from "./history-sentence";

it("should say the review history events", () => {
  const history = [
    entry("revise", "review", "revise", "comments"),
    entry("rebased", "review", "review"),
    entry("round cap reached", "review", "review", "comments"),
    entry("route auto", "review", "review", "low"),
    entry("route human", "review", "review", "touches billing"),
    entry("comment r12 done", "revise", "revise", "renamed"),
    entry("ready to merge", "review", "merging", "route auto"),
    entry("merge postponed", "merging", "review", "comments"),
    entry("merge failed", "merging", "merging", "Head branch was modified"),
    entry("merged", "merging", "closed", "squash"),
    entry("merged outside", "review", "closed"),
    entry("pull request closed", "review", "review"),
  ];

  expect(history.map(historySentence)).toEqual([
    "Sent to revise: comments.",
    "The factory rebased the branch.",
    "Too many revise rounds: stopped for you: comments.",
    "Route: merges alone: low.",
    "Route: needs a person: touches billing.",
    "Comment r12: done: renamed.",
    "Ready to merge: route auto.",
    "Merge put off: comments.",
    "The merge failed: Head branch was modified.",
    "Merged: squash.",
    "Merged outside the factory.",
    "The pull request was closed.",
  ]);
});

it("should say in words everything the factory records in a task's history", () => {
  const history = [
    entry("created", "backlog", "backlog"),
    entry("started", "backlog", "planning"),
    entry("agent started", "planning", "planning"),
    entry("needs-human", "planning", "planning", "the planner has questions"),
    entry("answered", "planning", "planning", "Q1=b"),
    entry("reported done", "planning", "planning"),
    entry("gate failed", "planning", "planning", "questions answered"),
    entry(
      "agent stalled",
      "planning",
      "planning",
      "the agent reported no outcome",
    ),
    entry("done", "planning", "ready-to-build"),
    entry("feedback", "ready-to-build", "planning", "split the migration"),
    entry("approved", "ready-to-build", "building"),
    entry(
      "reported plan-gap",
      "building",
      "building",
      "no migration in the plan",
    ),
    entry("plan-gap", "building", "planning", "no migration in the plan"),
    entry("decided", "verification", "verification", "F2=fix"),
    entry("closed", "review", "closed"),
    entry("cancelled", "building", "cancelled"),
  ];

  expect(history.map(historySentence)).toEqual([
    "Task added to the backlog.",
    "You started planning.",
    "An agent started planning.",
    "Stopped for you: the planner has questions.",
    "You answered: Q1=b.",
    "The agent said it is done.",
    "Checks failed: questions answered.",
    "The agent ended with nothing to act on: the agent reported no outcome.",
    "Moved to Ready to build.",
    "You sent the plan back: split the migration.",
    "You approved the plan.",
    "The agent found a gap in the plan: no migration in the plan.",
    "Back to Planning for a gap in the plan: no migration in the plan.",
    "You decided: F2=fix.",
    "You closed the task.",
    "You cancelled the task.",
  ]);
});

it("should say the description was edited", () => {
  expect(historySentence(entry("edited", "backlog", "backlog"))).toEqual("You edited the description.");
});

it("should show as it is a history event it does not know", () => {
  expect(
    historySentence(entry("reopened", "closed", "backlog", "by hand")),
  ).toEqual("reopened: by hand.");
});

it("should say the plan went to building by auto build", () => {
  expect([
    historySentence(entry("auto build", "planning", "building")),
    historySentence(entry("auto build", "planning", "building", "plan revised after: overdue")),
  ]).toEqual([
    "The plan went to building without approval (auto build).",
    "The plan went to building without approval (auto build): plan revised after: overdue.",
  ]);
});

function entry(
  event: string,
  from: Phase,
  to: Phase,
  note?: string,
): HistoryEntry {
  return { at: "2026-12-01T10:00:00+00:00", event, from, to, note };
}
