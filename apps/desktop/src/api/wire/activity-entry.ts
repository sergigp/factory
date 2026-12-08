import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";
import { TIMELINE_KINDS, WireTimelineEntry } from "./timeline-entry";
import { kindField, withoutUnknownKinds } from "./without-unknown-kinds";

/** The server's JSON for an entry of a project's activity, read as an `ActivityEntry`. */
export const WireActivityEntry = z.object({
  task: z.string(),
  number: absentWhenNull(z.number()),
  title: absentWhenNull(z.string()),
  entry: WireTimelineEntry,
});
export type WireActivityEntry = z.output<typeof WireActivityEntry>;

/** `GET …/activity`, newest first. An entry whose timeline entry is of a
 * kind the app does not know (a newer server's) is left out of `entries`;
 * `sent` says what the server sent before that: how many entries, and the
 * time of the oldest, when it can be read. */
export const WireActivity = z.preprocess(
  withSent,
  z.object({
    entries: withoutUnknownKinds(WireActivityEntry, TIMELINE_KINDS, (raw) => kindField(entryField(raw))),
    sent: z.object({ count: z.number(), oldestAt: z.string().optional() }).optional(),
  }),
);

/** The body with what its entries were as sent, before any is left out. */
function withSent(raw: unknown): unknown {
  if (typeof raw !== "object" || raw === null || !("entries" in raw) || !Array.isArray(raw.entries)) {
    return raw;
  }
  const at = atField(entryField(raw.entries.at(-1)));
  return { ...raw, sent: { count: raw.entries.length, oldestAt: typeof at === "string" ? at : undefined } };
}

/** The `entry` field of an object's JSON; undefined for anything else. */
function entryField(raw: unknown): unknown {
  return typeof raw === "object" && raw !== null && "entry" in raw ? raw.entry : undefined;
}

/** The `at` field of an object's JSON; undefined for anything else. */
function atField(raw: unknown): unknown {
  return typeof raw === "object" && raw !== null && "at" in raw ? raw.at : undefined;
}
