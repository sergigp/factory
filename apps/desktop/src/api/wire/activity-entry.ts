import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";
import { WireTimelineEntry } from "./timeline-entry";

/** The server's JSON for an entry of a project's activity, read as an `ActivityEntry`. */
export const WireActivityEntry = z.object({
  task: z.string(),
  number: absentWhenNull(z.number()),
  title: absentWhenNull(z.string()),
  entry: WireTimelineEntry,
});
export type WireActivityEntry = z.output<typeof WireActivityEntry>;

/** `GET …/activity`, newest first. */
export const WireActivity = z.object({ entries: z.array(WireActivityEntry) });
