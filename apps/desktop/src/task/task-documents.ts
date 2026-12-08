import type { PlanFile, Route, TaskDetail, TimelineEntry } from "../api/factory";
import { count } from "../board/count";
import type { Need } from "../board/need";
import { needWaitsOnYou } from "../board/waiting-on-you";
import type { ActivityItem } from "./activity";
import { isMerged } from "./closed-card-text";
import { planFileName, taskListProgress } from "../api/plan-files";
import { planFilesInOrder } from "./plan-files";
import { numberOf } from "./pull-request-facts";
import { dollars, phaseUsage } from "./usage";

export type TaskDocument =
  | "request"
  | "proposal"
  | "design"
  | "specs"
  | "tasks"
  | "questions"
  | "findings"
  | "route"
  | "checks"
  | "changes"
  | "pull-request"
  | "usage"
  | "sessions"
  | "activity";

export type DocumentGroup = "Request" | "Plan" | "Decisions" | "Proof" | "Usage" | "Agents";

export type GateRound = Extract<TimelineEntry, { kind: "gate" }>;

/** One row of the list "Documents": its label, its count or state, and the count's tone. */
export interface DocumentRow {
  readonly id: TaskDocument;
  readonly group: DocumentGroup;
  readonly label: string;
  readonly count: string | undefined;
  readonly tone: "human" | "done" | "failure" | "muted" | undefined;
  /** False for a placeholder ("after planning", "not found"): greyed, not clickable. */
  readonly selectable: boolean;
}

const ROUTES: Record<Route["kind"], string> = { auto: "merges alone", human: "needs a person", unknown: "unknown" };

/** The plan files with a document of their own. */
export const OWN_PLAN_FILES = ["proposal.md", "design.md", "tasks.md"];

/** The documents the task has, in list order, each with its count; `gates` are the timeline's gate rounds, undefined while unread. */
export function documentsOf(detail: TaskDetail, activity: readonly ActivityItem[], gates: readonly GateRound[] | undefined): DocumentRow[] {
  const { task, plan_files: files, questions, findings, sessions, attachments } = detail;
  const named = (name: string) => files.find((file) => planFileName(file.path, task.plan) === name);
  const row = (id: TaskDocument, group: DocumentGroup, label: string, said?: string, tone?: DocumentRow["tone"]): DocumentRow => ({ id, group, label, count: said, tone, selectable: true });

  const placeholder = (id: TaskDocument, label: string, said: string): DocumentRow => ({ ...row(id, "Plan", label, said, "muted"), selectable: false });

  const ended = task.phase === "closed" || task.phase === "cancelled";
  const history = detail.history;
  /** Whether the task ever went further than the backlog. */
  const begun =
    (task.phase !== "backlog" && task.phase !== "cancelled") || history.some((entry) => entry.to !== "backlog" && entry.to !== "cancelled");

  const planRows = () => {
    if (ended && files.length === 0 && history.some((entry) => entry.from === "planning" && entry.to !== "planning")) {
      return [
        placeholder("proposal", "Proposal", "not found"),
        placeholder("design", "Design", "not found"),
        placeholder("specs", "Specs", "not found"),
        placeholder("tasks", "Tasks", "not found"),
      ];
    }
    const list = named("tasks.md");
    const progress = list ? taskListProgress(list.markdown) : undefined;
    const specs = specFiles(files, task.plan);
    const unwritten = task.phase === "backlog" || task.phase === "planning";
    return [
      named("proposal.md") ? row("proposal", "Plan", "Proposal") : unwritten && placeholder("proposal", "Proposal", "after planning"),
      named("design.md") && row("design", "Plan", "Design"),
      specs.length > 0 && row("specs", "Plan", "Specs", String(specs.length)),
      list && row("tasks", "Plan", "Tasks", progress && `${progress.done} of ${progress.total}`, progress && progress.done === progress.total ? "done" : undefined),
    ];
  };
  const questionsRow = () => {
    if (questions.length === 0) {
      return begun && row("questions", "Decisions", "Questions", "none", "muted");
    }
    const open = questions.filter((question) => question.status === "open").length;
    return open > 0
      ? row("questions", "Decisions", "Questions", `${open} open · ${questions.length}`, "human")
      : row("questions", "Decisions", "Questions", `${questions.length} answered`);
  };
  const findingsRow = () => {
    if (findings.length === 0) {
      return begun && row("findings", "Decisions", "Findings", ended ? "none" : "none yet", "muted");
    }
    const waiting = findings.filter((finding) => finding.status === "needs-decision").length;
    if (waiting > 0) {
      return row("findings", "Decisions", "Findings", `${findings.length} · ${waiting} to decide`, "human");
    }
    return row("findings", "Decisions", "Findings", `${findings.length} · ${task.phase === "verification" ? "live" : "all decided"}`);
  };
  const routeRow = () => task.route && row("route", "Decisions", "Route", ROUTES[task.route.kind]);
  const checksRow = () => {
    const latest = gates?.[gates.length - 1];
    if (latest === undefined) {
      return task.worktree !== undefined && row("checks", "Proof", "Checks", gates && "not run yet", "muted");
    }
    return latest.passed
      ? row("checks", "Proof", "Checks", "passed", "done")
      : row("checks", "Proof", "Checks", `${latest.checks.filter((check) => !check.passed).length} failing`, "failure");
  };
  const pullRequestRow = () => {
    const url = task.pull_request_url;
    if (url === undefined) {
      return false;
    }
    return isMerged(detail) ? row("pull-request", "Proof", "Pull request", "merged", "done") : row("pull-request", "Proof", "Pull request", numberOf(url));
  };
  const usageRow = () => {
    const rows = phaseUsage(sessions);
    const total = rows[rows.length - 1];
    return total && row("usage", "Usage", "Cost and tokens", `${dollars(total.costUsd)}${total.withoutCost > 0 ? "+" : ""}`);
  };

  return [
    row("request", "Request", "Your request", attachments.length > 0 ? count(attachments.length, "image") : undefined),
    ...planRows(),
    questionsRow(),
    findingsRow(),
    routeRow(),
    checksRow(),
    task.changes && row("changes", "Proof", "Changes", count(task.changes.files, "file")),
    pullRequestRow(),
    usageRow(),
    (sessions.length > 0 || begun) && row("sessions", "Agents", "Sessions and logs", String(sessions.length)),
    activity.length > 0 && row("activity", "Agents", "Activity"),
  ].filter((candidate): candidate is DocumentRow => Boolean(candidate));
}

/** Proposal (else the first plan document) when the need is "plan" and the task has one; "request" otherwise. */
export function openingDocument(need: Need, rows: readonly DocumentRow[]): TaskDocument {
  return (need === "plan" ? rows.find((row) => row.group === "Plan" && row.selectable)?.id : undefined) ?? "request";
}

/** The document after the task was read again: the opening one when the need changed to one that waits on
 * the human other than "agent-idle" (it shows for a moment between two sessions), "request" when `selected`
 * is gone, `selected` otherwise. */
export function documentAfterUpdate(selected: TaskDocument, before: Need, after: Need, rows: readonly DocumentRow[]): TaskDocument {
  if (after !== before && after !== "agent-idle" && needWaitsOnYou(after)) {
    return openingDocument(after, rows);
  }
  return rows.some((row) => row.id === selected && row.selectable) ? selected : "request";
}

/** Plan files but proposal.md, design.md and tasks.md, in path order. */
export function specFiles(files: readonly PlanFile[], folder: string | undefined): PlanFile[] {
  return planFilesInOrder([...files], folder).filter((file) => !OWN_PLAN_FILES.includes(planFileName(file.path, folder)));
}
