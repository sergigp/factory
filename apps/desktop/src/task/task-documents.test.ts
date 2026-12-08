import { expect, it } from "vitest";
import type { Phase, Finding, Question, TaskDetail } from "../api/factory";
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

it("should colour counts only when they matter", () => {
  const question = (status: Question["status"]) => ({ id: "Q1", status }) as Question;
  const gate = (passed: boolean) => ({ kind: "gate", passed, checks: [{ name: "lint", passed, detail: "" }] }) as GateRound;
  const merged = { state: "merged" as const, review: "approved" as const, up_to_date: true, checks: [] };
  const task = aTask({ phase: "building", worktree: "/w", plan: "plan", pull_request_url: "https://github.com/a/b/pull/48" });
  const plan_files = [{ path: "plan/tasks.md", markdown: "- [x] one" }];
  const tones = (rows: DocumentRow[]) => Object.fromEntries(rows.filter((row) => row.count !== undefined).map((row) => [row.id, [row.count, row.tone]]));

  expect([
    tones(documentsOf(aDetail({ task, plan_files, questions: [question("open")] }), [], [gate(false)])),
    tones(documentsOf(aDetail({ task: { ...task, pull_request_status: merged }, plan_files, questions: [question("answered")] }), [], [gate(true)])),
  ]).toMatchObject([
    { tasks: ["1 of 1", "done"], questions: ["1 open · 1", "human"], checks: ["1 failing", "failure"], "pull-request": ["#48", undefined] },
    { questions: ["1 answered", undefined], checks: ["passed", "done"], "pull-request": ["merged", "done"] },
  ]);
});

it("should say none and none yet for empty decisions", () => {
  const decisions = (phase: Phase) =>
    documentsOf(aDetail({ task: aTask({ phase }), history: [{ at: "2026-12-01T10:00:00Z", event: "started", from: "backlog", to: "planning" }] }), [], [])
      .filter((row) => row.group === "Decisions")
      .map((row) => [row.count, row.tone]);

  expect([decisions("building"), decisions("closed")]).toEqual([
    [["none", "muted"], ["none yet", "muted"]],
    [["none", "muted"], ["none", "muted"]],
  ]);
});

it("should list proposal after planning in the backlog", () => {
  const rows = documentsOf(aDetail({}), [], []);

  expect(rows.map((row) => [row.label, row.count, row.selectable])).toEqual([
    ["Your request", undefined, true],
    ["Proposal", "after planning", false],
  ]);
});

it("should list the plan as not found on an ended task", () => {
  const history = [{ at: "2026-12-01T10:00:00Z", event: "done", from: "planning", to: "ready-to-build" } as const];

  const rows = documentsOf(aDetail({ task: aTask({ phase: "closed" }), history }), [], []);

  expect(rows.filter((row) => row.group === "Plan").map((row) => [row.label, row.count, row.selectable])).toEqual(
    ["Proposal", "Design", "Specs", "Tasks"].map((label) => [label, "not found", false]),
  );
});

it("should not list the plan of a task never planned", () => {
  const history = [{ at: "2026-12-01T10:00:00Z", event: "cancelled", from: "backlog", to: "cancelled" } as const];

  const rows = documentsOf(aDetail({ task: aTask({ phase: "cancelled" }), history }), [], []);

  expect(rows.map((row) => row.id)).toEqual(["request"]);
});

it("should list the route under decisions", () => {
  const route = (kind: "auto" | "human") => aTask({ phase: "review", route: { kind, reasons: [], set_by_person: false } });

  const rows = (["auto", "human"] as const).map((kind) => documentsOf(aDetail({ task: route(kind) }), [], []).find((row) => row.id === "route"));

  expect(rows.map((row) => [row?.group, row?.label, row?.count])).toEqual([
    ["Decisions", "Route", "merges alone"],
    ["Decisions", "Route", "needs a person"],
  ]);
});

function aDetail(overrides: Partial<TaskDetail>): TaskDetail {
  return { task: aTask(), questions: [], findings: [], history: [], plan_files: [], sessions: [], attachments: [], ...overrides };
}
