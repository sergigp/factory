import { act, renderHook } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { startNewFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { withFactory } from "../test-support/render-with-factory";
import { addedAgo, ago, clock, dayHeading, elapsed, endedDay, shortDate, timeInPhase, timeOfDay, untilText, useNow, weekdayTime } from "./time";

const NOW = new Date(2026, 11, 2, 12, 0);

afterEach(() => {
  vi.useRealTimers();
});

it("should say days for a task added a day or more ago, a date after a week", () => {
  expect([
    addedAgo(minutesBefore(NOW, 90), NOW),
    addedAgo(minutesBefore(NOW, 24 * 60), NOW),
    addedAgo(minutesBefore(NOW, 3 * 24 * 60 + 30), NOW),
    addedAgo(minutesBefore(NOW, 9 * 24 * 60), NOW),
  ]).toEqual(["1 h ago", "yesterday", "3 d ago", "23 Nov"]);
});

it("should say just now for less than a minute ago", () => {
  expect(ago(minutesBefore(NOW, 0.5), NOW)).toEqual("just now");
});

it("should say minutes for less than an hour ago", () => {
  expect([1, 12, 59].map((minutes) => ago(minutesBefore(NOW, minutes), NOW))).toEqual(["1 m ago", "12 m ago", "59 m ago"]);
});

it("should say hours for less than a day ago", () => {
  expect([60, 179, 24 * 60 - 1].map((minutes) => ago(minutesBefore(NOW, minutes), NOW))).toEqual(["1 h ago", "2 h ago", "23 h ago"]);
});

it("should say the date for a day ago or more", () => {
  expect(ago(new Date(2026, 10, 28, 9, 30).toISOString(), NOW)).toEqual("28 Nov");
});

it("should say a date as its day and short month", () => {
  expect(shortDate(new Date(2026, 0, 5, 12, 0).toISOString())).toEqual("5 Jan");
});

it("should say the time of day for a moment of today", () => {
  expect(clock(new Date(2026, 11, 2, 9, 5).toISOString(), NOW)).toEqual("09:05");
});

const TODAY = new Date(2026, 11, 4, 12, 0);

it("should say a time of today as hours and minutes", () => {
  expect(clock(new Date(2026, 11, 4, 11, 42).toISOString(), TODAY)).toEqual("11:42");
});

it("should say a time of an earlier day with its date and time", () => {
  expect(clock(new Date(2026, 11, 3, 18, 2).toISOString(), TODAY)).toEqual("3 Dec 18:02");
});

it("should say a time of an earlier year with its year", () => {
  expect(clock(new Date(2025, 10, 28, 9, 15).toISOString(), TODAY)).toEqual("28 Nov 2025 09:15");
});

it("should head a day as today, yesterday or its date", () => {
  const times = [new Date(2026, 11, 4, 9, 10), new Date(2026, 11, 3, 18, 2), new Date(2026, 11, 1, 11, 0)].map((at) => at.toISOString());

  expect(times.map((at) => [dayHeading(at, TODAY), timeOfDay(at)])).toEqual([
    ["Today", "09:10"],
    ["Yesterday", "18:02"],
    ["1 Dec", "11:00"],
  ]);
});

it("should head a day of an earlier year with its year", () => {
  expect(dayHeading(new Date(2025, 10, 28, 9, 15).toISOString(), TODAY)).toEqual("28 Nov 2025");
});

it("should say elapsed times under a minute, in minutes and in hours", () => {
  expect([0.5, 23, 65].map((minutes) => elapsed(minutesBefore(NOW, minutes), NOW))).toEqual(["<1 m", "23 m", "1 h 5 m"]);
});

it("should say just now for less than a minute in a phase", () => {
  expect([0, 0.5].map((minutes) => timeInPhase(minutesBefore(NOW, minutes), NOW))).toEqual(["just now", "just now"]);
});

it("should say the time in a phase in days, hours and minutes, leaving out zero parts", () => {
  expect([1, 59, 60, 65, 24 * 60, 24 * 60 + 3 * 60, 2 * 24 * 60 + 3 * 60 + 5].map((minutes) => timeInPhase(minutesBefore(NOW, minutes), NOW))).toEqual([
    "1 m",
    "59 m",
    "1 h",
    "1 h 5 m",
    "1 d",
    "1 d 3 h",
    "2 d 3 h 5 m",
  ]);
});

it("should refresh the current time every half minute", () => {
  // The refresh is a real interval: only it is faked, the time is the clock's.
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
  const clock = fakeClock(NOW);
  startNewFake({ projects: [], clock });
  const { result } = renderHook(() => useNow(), { wrapper: withFactory() });
  const first = result.current;
  clock.set(new Date(NOW.getTime() + 30_000));

  act(() => {
    vi.advanceTimersByTime(30_000);
  });

  expect([first, result.current]).toEqual([NOW, new Date(NOW.getTime() + 30_000)]);
});

it("should say the weekday and time of a weekly reset", () => {
  expect(weekdayTime(new Date(2026, 11, 9, 22, 0).toISOString())).toBe("Wed 22:00");
});

it("should say how long until a reset", () => {
  const now = new Date(2026, 11, 6, 14, 0);
  const in_ = (minutes: number) => new Date(now.getTime() + minutes * 60_000).toISOString();

  expect([42, 240, 3 * 24 * 60 + 8 * 60, 5, -10].map((minutes) => untilText(in_(minutes), now))).toEqual(["42 m", "4 h 0 m", "3 d 8 h", "5 m", "0 m"]);
});

function minutesBefore(now: Date, minutes: number): string {
  return new Date(now.getTime() - minutes * 60_000).toISOString();
}

it("should say the day something ended as today, yesterday or on its ordinal date", () => {
  const now = new Date(2026, 11, 8, 12, 0);
  const on = (month: number, day: number, year = 2026) => new Date(year, month, day, 10, 0).toISOString();

  expect([on(11, 8), on(11, 7), on(11, 1), on(11, 2), on(11, 3), on(10, 11), on(10, 22), on(10, 4, 2025)].map((iso) => endedDay(iso, now))).toEqual([
    "today",
    "yesterday",
    "on Dec 1st",
    "on Dec 2nd",
    "on Dec 3rd",
    "on Nov 11th",
    "on Nov 22nd",
    "on Nov 4th, 2025",
  ]);
});
