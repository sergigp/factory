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
 * kind the app does not know (a newer server's) is left out. */
export const WireActivity = z.object({ entries: withoutUnknownKinds(WireActivityEntry, TIMELINE_KINDS, (raw) => kindField(entryField(raw))) });

/** The `entry` field of an object's JSON; undefined for anything else. */
function entryField(raw: unknown): unknown {
  return typeof raw === "object" && raw !== null && "entry" in raw ? raw.entry : undefined;
}
