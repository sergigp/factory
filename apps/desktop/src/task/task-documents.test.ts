import { expect, it } from "vitest";
import type { Finding, Question, TaskDetail } from "../api/factory";
import { aTask } from "../test-support/task-builder";
import { documentAfterUpdate, documentsOf, openingDocument, type DocumentRow, type GateRound } from "./task-documents";

it("should list documents in order and hide empty ones", () => {
  const files = ["tasks.md", "specs/a/spec.md", "design.md", "proposal.md"].map((name) => ({ path: `plan/${name}`, markdown: "- [x] one" }));

  const full = documentsOf(aDetail({ sessions: [], task: aTask({ plan: "plan", worktree: "/w", pull_request_url: "https://github.com/a/b/pull/48", changes: { files: 14, insertions: 1, deletions: 0 } }), plan_files: files }), [], []);
  const bare = documentsOf(aDetail({}), [], []);

  expect([full.map((row) => [row.label, row.count]), bare.map((row) => row.id)]).toEqual([
    [
      ["Your request", undefined],
      ["Proposal", undefined],
      ["Design", undefined],
      ["Specs", "1"],
      ["Tasks", "1 of 1"],
      ["Checks", "not run yet"],
      ["Changes", "14 files"],
      ["Pull request", "#48"],
    ],
    ["request", "proposal"],
  ]);
});

it("should count questions, findings and checks", () => {
  const question = (status: Question["status"]) => ({ id: "Q1", status }) as Question;
  const finding = { id: "F1", status: "left" } as Finding;
  const failed = { kind: "gate", passed: false, checks: [{ name: "lint", passed: false, detail: "" }] } as GateRound;
  const counts = (rows: DocumentRow[]) => rows.filter((row) => ["questions", "findings", "checks"].includes(row.id)).map((row) => [row.count, row.tone]);
  const task = aTask({ worktree: "/w", phase: "building" });

  expect([
    counts(documentsOf(aDetail({ task, questions: [question("open"), question("answered")], findings: [finding] }), [], [failed])),
    counts(documentsOf(aDetail({ questions: [question("answered")], findings: [{ ...finding, status: "needs-decision" }] }), [], [])),
  ]).toEqual([
    [
      ["1 open · 2", "human"],
      ["1 · all decided", undefined],
      ["1 failing", "failure"],
    ],
    [
      ["1 answered", undefined],
      ["1 · 1 to decide", "human"],
    ],
  ]);
});

it("should open on the proposal only for a plan to judge", () => {
  const rows = documentsOf(aDetail({ task: aTask({ phase: "building" }), plan_files: [{ path: "proposal.md", markdown: "" }] }), [], []);

  expect([openingDocument("plan", rows), openingDocument("questions", rows)]).toEqual(["proposal", "request"]);
});

it("should keep the document unless the need turns to a human one", () => {
  const rows = documentsOf(aDetail({ task: aTask({ phase: "building" }), plan_files: [{ path: "proposal.md", markdown: "" }] }), [], []);

  expect([
    documentAfterUpdate("sessions", "agent", "plan", rows),
    documentAfterUpdate("sessions", "agent", "agent-idle", rows),
    documentAfterUpdate("tasks", "agent", "agent", rows),
  ]).toEqual(["proposal", "sessions", "request"]);
});

function aDetail(overrides: Partial<TaskDetail>): TaskDetail {
  return { task: aTask(), questions: [], findings: [], history: [], plan_files: [], sessions: [], attachments: [], ...overrides };
}
