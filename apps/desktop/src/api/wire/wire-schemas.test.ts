import { expectTypeOf, it } from "vitest";
import type {
  ActivityEntry,
  Archive,
  ArchiveStats,
  Attachment,
  Comment,
  Finding,
  GateCheck,
  HistoryEntry,
  ProjectBoard,
  Question,
  SchedulerStatus,
  Task,
  TimelineEntry,
} from "../factory";
import type { ServerEvent } from "../server-events";
import type { WireActivityEntry } from "./activity-entry";
import type { WireArchive } from "./archive";
import type { WireArchiveStats } from "./archive-stats";
import type { WireAttachment } from "./attachment";
import type { WireComment } from "./comment";
import type { WireFinding } from "./finding";
import type { WireGateCheck } from "./gate-check";
import type { WireHistoryEntry } from "./history-entry";
import type { WireProjectBoard } from "./project-board";
import type { WireQuestion } from "./question";
import type { WireSchedulerStatus } from "./scheduler-status";
import type { WireServerEvent } from "./server-event";
import type { WireTask } from "./task";
import type { TIMELINE_KINDS, WireTimelineEntry } from "./timeline-entry";

// Checked by tsc: a body read with a schema is the app's own type, with no cast.
it("should read every body as the app's own type", () => {
  expectTypeOf<WireTask>().toExtend<Task>();
  expectTypeOf<WireProjectBoard>().toExtend<ProjectBoard>();
  expectTypeOf<WireAttachment>().toExtend<Attachment>();
  expectTypeOf<WireQuestion>().toExtend<Question>();
  expectTypeOf<WireFinding>().toExtend<Finding>();
  expectTypeOf<WireGateCheck>().toExtend<GateCheck>();
  expectTypeOf<WireHistoryEntry>().toExtend<HistoryEntry>();
  expectTypeOf<WireTimelineEntry>().toExtend<TimelineEntry>();
  expectTypeOf<WireActivityEntry>().toExtend<ActivityEntry>();
  expectTypeOf<WireArchive>().toExtend<Archive>();
  expectTypeOf<WireArchiveStats>().toExtend<ArchiveStats>();
  expectTypeOf<WireSchedulerStatus>().toExtend<SchedulerStatus>();
  expectTypeOf<WireComment>().toExtend<Comment>();
  expectTypeOf<WireServerEvent>().toExtend<ServerEvent>();
});

// Checked by tsc: the timeline's entries of a kind not in the list are left out, so the list is every kind.
it("should know every kind of timeline entry", () => {
  expectTypeOf<(typeof TIMELINE_KINDS)[number]>().toEqualTypeOf<TimelineEntry["kind"]>();
});
