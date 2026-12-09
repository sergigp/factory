import { expect, it } from "vitest";
import type { Finding, HistoryEntry, TaskDetail } from "../api/factory";
import { aPaidSession } from "../test-support/archived-fake-task-builder";
import { aTask } from "../test-support/task-builder";
import { closedFigures, closedOutcome } from "./closed-card-text";

const ENDED = new Date(2026, 11, 7, 16, 30).toISOString();

it("should say when it merged, and nothing of how", () => {
  expect([aClosed("merged", "squash"), aClosed("merged outside")].map(closedOutcome)).toEqual([
    { kind: "merged", title: "✓ Merged", line: "7 Dec 16:30" },
    { kind: "merged", title: "✓ Merged", line: "7 Dec 16:30" },
  ]);
});

it("should say closed without a merged pull request", () => {
  expect(closedOutcome(aClosed("pull request closed"))).toEqual({ kind: "closed", title: "Closed", line: "7 Dec 16:30" });
});

it("should say a cancelled task kept its branch", () => {
  expect(closedOutcome(aCancelled("a-task"))).toEqual({ kind: "cancelled", title: "✕ Cancelled", line: "by you · 7 Dec · branch kept" });
});

it("should leave out the branch kept without a branch", () => {
  expect(closedOutcome(aCancelled(undefined)).line).toBe("by you · 7 Dec");
});

it("should sum agent time and cost", () => {
  const sessions = [{ ...aPaidSession("planning", 1.25), seconds: 960 }, { ...aPaidSession("building", 10.2), seconds: 3600 }];

  expect(closedFigures({ ...aClosed("merged"), sessions, findings: [{} as Finding] })).toEqual([
    { value: "1 h 16 m", label: "agent time" },
    { value: "$11.45", label: "cost" },
    { value: "1 finding", label: "all decided" },
  ]);
});

it("should say the route the task took", () => {
  const route = (set_by_person: boolean) => ({ ...aClosed("merged"), task: aTask({ phase: "closed", route: { kind: "auto", reasons: [], set_by_person } }) });

  expect([closedFigures(route(false)).at(-1), closedFigures(route(true)).at(-1)]).toEqual([
    { value: "Merges alone", label: "route" },
    { value: "Merges alone", label: "route, set by you" },
  ]);
});

it("should leave out findings if none", () => {
  expect(closedFigures(aClosed("merged")).map((figure) => figure.label)).toEqual(["agent time", "cost"]);
});

function aClosed(event: string, note?: string): TaskDetail {
  return aDetail(aTask({ phase: "closed", updated_at: ENDED }), { at: ENDED, event, from: "merging", to: "closed", note });
}

function aCancelled(kept_branch: string | undefined): TaskDetail {
  return aDetail(aTask({ phase: "cancelled", kept_branch, updated_at: ENDED }), { at: ENDED, event: "cancelled", from: "building", to: "cancelled" });
}

function aDetail(task: TaskDetail["task"], ending: HistoryEntry): TaskDetail {
  return { task, questions: [], findings: [], history: [ending], plan_files: [], sessions: [], attachments: [] };
}
