import { useEffect, useState } from "react";
import { useClock } from "./clock-context";

/** The current time on the app's clock, refreshed often enough for "5 m ago" to stay true. */
export function useNow(): Date {
  const clock = useClock();
  const [now, setNow] = useState(() => clock.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(clock.now()), 30_000);
    return () => clearInterval(timer);
  }, [clock]);
  return now;
}

/** "just now", "12 m ago", "3 h ago", "28 Nov". */
export function ago(iso: string, now: Date): string {
  const minutes = Math.floor((now.getTime() - new Date(iso).getTime()) / 60_000);
  if (minutes < 1) {
    return "just now";
  }
  if (minutes < 60) {
    return `${minutes} m ago`;
  }
  if (minutes < 24 * 60) {
    return `${Math.floor(minutes / 60)} h ago`;
  }
  return shortDate(iso);
}

/** "just now", "12 m ago", "3 h ago", "yesterday", "3 d ago", "28 Nov": like `ago`, with days said. */
export function addedAgo(iso: string, now: Date): string {
  const days = Math.floor((now.getTime() - new Date(iso).getTime()) / (24 * 60 * 60_000));
  if (days < 1) {
    return ago(iso, now);
  }
  if (days === 1) {
    return "yesterday";
  }
  return days < 7 ? `${days} d ago` : shortDate(iso);
}

export function shortDate(iso: string): string {
  return new Date(iso).toLocaleDateString("en-GB", { day: "numeric", month: "short" });
}

/** "11:42" for today, "3 Dec 11:42" for earlier this year, "28 Nov 2025 09:15" before. */
export function clock(iso: string, now: Date): string {
  const at = new Date(iso);
  const time = at.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" });
  if (at.toDateString() === now.toDateString()) {
    return time;
  }
  const year = at.getFullYear() === now.getFullYear() ? "" : ` ${at.getFullYear()}`;
  return `${shortDate(iso)}${year} ${time}`;
}

/** "Today", "Yesterday", "3 Dec", "28 Nov 2025", by local day. */
export function dayHeading(iso: string, now: Date): string {
  const at = new Date(iso);
  const yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1);
  if (at.toDateString() === now.toDateString()) {
    return "Today";
  }
  if (at.toDateString() === yesterday.toDateString()) {
    return "Yesterday";
  }
  return at.getFullYear() === now.getFullYear() ? shortDate(iso) : `${shortDate(iso)} ${at.getFullYear()}`;
}

/** "15:31", 24-hour, en-GB. */
export function timeOfDay(iso: string): string {
  return new Date(iso).toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" });
}

/** The full date and time to the second, for a title. */
export function fullTime(iso: string): string {
  return new Date(iso).toLocaleString("en-GB", { dateStyle: "full", timeStyle: "medium" });
}

/** How long since `iso`, to the minute: "just now", "1 m", "1 h 5 m", "2 d 3 h". */
export function timeInPhase(iso: string, now: Date): string {
  const minutes = Math.floor((now.getTime() - new Date(iso).getTime()) / 60_000);
  if (minutes < 1) {
    return "just now";
  }
  const parts: [number, string][] = [
    [Math.floor(minutes / (24 * 60)), "d"],
    [Math.floor(minutes / 60) % 24, "h"],
    [minutes % 60, "m"],
  ];
  return parts
    .filter(([amount]) => amount > 0)
    .map(([amount, unit]) => `${amount} ${unit}`)
    .join(" ");
}

/** How long since `iso`: "<1 m", "23 m", "1 h 5 m". */
export function elapsed(iso: string, now: Date): string {
  return lasted((now.getTime() - new Date(iso).getTime()) / 1000);
}

/** A duration in seconds: "<1 m", "23 m", "1 h 5 m". */
export function lasted(seconds: number): string {
  const minutes = Math.floor(seconds / 60);
  if (minutes < 1) {
    return "<1 m";
  }
  if (minutes < 60) {
    return `${minutes} m`;
  }
  return `${Math.floor(minutes / 60)} h ${minutes % 60} m`;
}

/** "1m 15s", or undefined when not known. */
export function duration(seconds: number | undefined): string | undefined {
  return seconds === undefined
    ? undefined
    : `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
}

/** "Wed 22:00": the weekday and the time of day, 24-hour, en-GB. */
export function weekdayTime(iso: string): string {
  const at = new Date(iso);
  const day = at.toLocaleDateString("en-GB", { weekday: "short" });
  return `${day} ${timeOfDay(iso)}`;
}

/** How long until `iso`: "42 m" under an hour, "4 h 0 m" under a day, "3 d 8 h" otherwise; "0 m" once it has passed. */
export function untilText(iso: string, now: Date): string {
  const minutes = Math.max(0, Math.floor((new Date(iso).getTime() - now.getTime()) / 60_000));
  if (minutes < 60) {
    return `${minutes} m`;
  }
  if (minutes < 24 * 60) {
    return `${Math.floor(minutes / 60)} h ${minutes % 60} m`;
  }
  return `${Math.floor(minutes / (24 * 60))} d ${Math.floor(minutes / 60) % 24} h`;
}

/** When, by local day, something ended: "today", "yesterday", "on Dec 7th", "on Nov 4th, 2025". */
export function endedDay(iso: string, now: Date): string {
  const at = new Date(iso);
  const yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1);
  if (at.toDateString() === now.toDateString()) {
    return "today";
  }
  if (at.toDateString() === yesterday.toDateString()) {
    return "yesterday";
  }
  const day = monthDay(at);
  return at.getFullYear() === now.getFullYear() ? `on ${day}` : `on ${day}, ${at.getFullYear()}`;
}

/** "Fri, Dec 5th": the weekday, the month and the day, as the ended text says a day. */
export function weekdayMonthDay(at: Date): string {
  return `${at.toLocaleDateString("en-US", { weekday: "short" })}, ${monthDay(at)}`;
}

/** "Dec 5th". */
function monthDay(at: Date): string {
  return `${at.toLocaleDateString("en-US", { month: "short" })} ${ordinal(at.getDate())}`;
}

/** "1st", "2nd", "3rd", "4th", "11th", "22nd". */
function ordinal(day: number): string {
  const teen = day % 100 >= 11 && day % 100 <= 13;
  const suffix = teen ? "th" : ({ 1: "st", 2: "nd", 3: "rd" } as Record<number, string>)[day % 10] ?? "th";
  return `${day}${suffix}`;
}

/** "9 Dec 10:14": the day and the time of day, en-GB. */
export function dayAndTime(iso: string): string {
  return `${shortDate(iso)} ${timeOfDay(iso)}`;
}
