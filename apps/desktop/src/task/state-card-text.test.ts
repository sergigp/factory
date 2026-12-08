import { expect, it } from "vitest";
import type { Finding, Question } from "../api/factory";
import { aTask } from "../test-support/task-builder";
import { askedLine, askedWhen, asideStatus, needsYouHeading } from "./state-card-text";

const NOW = new Date("2026-12-04T11:18:00.000Z");

it("should head the needs you card by need", () => {
  const task = aTask({ phase: "publishing" });

  expect((["questions", "plan", "approve"] as const).map((need) => needsYouHeading(task, need))).toEqual([
    "Needs you · publishing is paused",
    "Needs you · the plan waits for your verdict",
    "Needs you · the pull request waits for your approval",
  ]);
});

it("should say which questions were asked", () => {
  const question = (id: string) => ({ id }) as Question;

  expect([askedLine(aTask(), [question("Q7")], NOW), askedLine(aTask(), [question("Q7"), question("Q9")], NOW)]).toEqual([
    "asked 18 m ago · question 7",
    "asked 18 m ago · questions 7–9",
  ]);
});

it("should say when you will be asked by phase", () => {
  const findings = [{}, {}, {}] as Finding[];

  expect([askedWhen(aTask({ phase: "building" }), findings), askedWhen(aTask({ phase: "verification" }), findings)]).toEqual([
    "You'll be asked only if the build gets stuck.",
    "You'll be asked only if a finding needs your call. So far: 3 findings.",
  ]);
});

it("should say the side status by need", () => {
  const task = aTask({ agent_started_at: "2026-12-04T11:14:00.000Z" });

  expect([
    asideStatus(task, "questions", undefined, NOW),
    asideStatus(task, "agent", undefined, NOW),
    asideStatus(task, "start", "2026-12-03T10:00:00.000Z", NOW),
  ]).toEqual([
    { text: "● waiting on you · 18 m", tone: "human" },
    { text: "● agent running · 4 m", tone: "running" },
    { text: "not started · added yesterday", tone: "muted" },
  ]);
});

it("should say merged, closed or cancelled with the day", () => {
  const updated_at = new Date(2026, 11, 7, 16, 30).toISOString();
  const status = (phase: "closed" | "cancelled", merged: boolean) =>
    asideStatus(aTask({ phase, updated_at }), "nothing", undefined, new Date(2026, 11, 9), undefined, undefined, merged);

  expect([status("closed", true), status("closed", false), status("cancelled", false)]).toEqual([
    { text: "✓ merged 7 Dec", tone: "done" },
    { text: "closed 7 Dec", tone: "muted" },
    { text: "✕ cancelled 7 Dec", tone: "muted" },
  ]);
});
