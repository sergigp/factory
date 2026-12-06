import { expect, it } from "vitest";
import type { Question, TaskDetail } from "../api/factory";
import type { Need } from "../board/task-text";
import { theFake } from "../test-support/fake-board";
import type { ActivityItem } from "./activity";
import { openingTab, tabAfterUpdate, tabLabel, tabsOf, type TaskTab } from "./task-tabs";

const ALL: TaskTab[] = ["overview", "plan", "questions", "activity", "logs"];

it("should list only the tabs a task has", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const bare: TaskDetail = { ...detail, plan_files: [], questions: [] };

  expect([
    tabsOf(detail, [CREATED]),
    tabsOf({ ...bare, plan_files: detail.plan_files }, [CREATED]),
    tabsOf({ ...bare, questions: detail.questions }, [CREATED]),
    tabsOf(bare, [CREATED]),
    tabsOf(bare, []),
  ]).toEqual([
    ALL,
    ["overview", "plan", "activity", "logs"],
    ["overview", "questions", "activity", "logs"],
    ["overview", "activity", "logs"],
    ["overview", "logs"],
  ]);
});

it("should label the questions tab with its count", () => {
  expect([tabLabel("questions", [question("answered")]), tabLabel("questions", [question("answered"), question("answered")]), tabLabel("plan", [])]).toEqual([
    "Questions · 1",
    "Questions · 2",
    "Plan",
  ]);
});

it("should label the questions tab with the open count if some are open", () => {
  expect(tabLabel("questions", [question("answered"), question("open"), question("open"), question("open")])).toEqual("Questions · 3 open");
});

it("should open on the plan if the plan waits for approval", () => {
  expect([openingTab("plan", ALL), openingTab("plan", ["overview", "activity", "logs"])]).toEqual(["plan", "overview"]);
});

it("should open on the overview if anything else waits on you", () => {
  const needs: Need[] = ["questions", "findings", "plan-gap", "blocked", "not-ready", "agent-idle"];

  expect(needs.map((need) => openingTab(need, ALL))).toEqual(needs.map(() => "overview"));
});

it("should open on the overview if nothing waits on you", () => {
  const needs: Need[] = ["start", "agent", "review", "approve", "merging", "queued", "paused", "limited", "nothing"];

  expect(needs.map((need) => openingTab(need, ALL))).toEqual(needs.map(() => "overview"));
});

it("should keep the selected tab if the need does not change", () => {
  expect([tabAfterUpdate("activity", "agent", "agent", ALL), tabAfterUpdate("logs", "questions", "questions", ALL)]).toEqual(["activity", "logs"]);
});

it("should keep the selected tab if the task stops waiting on you", () => {
  expect([tabAfterUpdate("plan", "plan", "agent", ALL), tabAfterUpdate("activity", "questions", "agent", ALL)]).toEqual(["plan", "activity"]);
});

it("should select the opening tab if the task starts waiting on you", () => {
  expect([tabAfterUpdate("logs", "agent", "plan", ALL), tabAfterUpdate("activity", "agent", "questions", ALL), tabAfterUpdate("plan", "agent", "blocked", ALL)]).toEqual([
    "plan",
    "overview",
    "overview",
  ]);
});

it("should keep the selected tab if the task's agent is idle", () => {
  expect([tabAfterUpdate("logs", "agent", "agent-idle", ALL), tabAfterUpdate("activity", "queued", "agent-idle", ALL)]).toEqual(["logs", "activity"]);
});

it("should fall back to the overview if the selected tab is gone", () => {
  expect(tabAfterUpdate("plan", "agent", "agent", ["overview", "activity", "logs"])).toEqual("overview");
});

const CREATED: ActivityItem = { kind: "history", at: "2026-12-04T10:00:00Z", actor: "factory", sentence: "Task added to the backlog.", full: undefined, log: undefined };

function question(status: Question["status"]): Question {
  return {
    id: "Q1",
    phase: "planning",
    question: "Which date formats should --due accept?",
    context: null,
    options: [],
    recommendation: "ISO",
    status,
    answer: status === "answered" ? "ISO" : null,
  };
}
