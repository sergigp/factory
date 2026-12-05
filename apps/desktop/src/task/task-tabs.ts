import type { Question, TaskDetail } from "../api/factory";
import { needWaitsOnYou, type Need } from "../board/task-text";
import type { ActivityItem } from "./activity";

export const TASK_TABS = ["overview", "plan", "questions", "activity", "logs"] as const;

export type TaskTab = (typeof TASK_TABS)[number];

const TAB_NAMES: Record<TaskTab, string> = {
  overview: "Overview",
  plan: "Plan",
  questions: "Questions",
  activity: "Activity",
  logs: "Logs",
};

/** The tabs the task has, in TASK_TABS order: Plan with plan files, Questions with questions, Activity with items. */
export function tabsOf(detail: TaskDetail, activity: readonly ActivityItem[]): TaskTab[] {
  const has: Record<TaskTab, boolean> = {
    overview: true,
    plan: detail.plan_files.length > 0,
    questions: detail.questions.length > 0,
    activity: activity.length > 0,
    logs: true,
  };
  return TASK_TABS.filter((tab) => has[tab]);
}

/** The tab's name without count: "Overview", "Plan", "Questions", "Activity", "Logs" (its panel's name). */
export function tabName(tab: TaskTab): string {
  return TAB_NAMES[tab];
}

/** The tab's label: its name, and for Questions "Questions · <n>" or "Questions · <k> open". */
export function tabLabel(tab: TaskTab, questions: readonly Question[]): string {
  if (tab !== "questions") {
    return tabName(tab);
  }
  const open = questions.filter((question) => question.status === "open").length;
  return `${tabName(tab)} · ${open > 0 ? `${open} open` : questions.length}`;
}

/** Plan when the need is "plan" and the tabs have it; Overview otherwise. */
export function openingTab(need: Need, tabs: readonly TaskTab[]): TaskTab {
  return need === "plan" && tabs.includes("plan") ? "plan" : "overview";
}

/** The tab after the task was read again: the opening tab when the need changed to one that waits on
 * the human (`needWaitsOnYou`) other than "agent-idle", Overview when `selected` is no longer in `tabs`,
 * `selected` otherwise. "agent-idle" moves no tab: it shows for a moment between two sessions of a
 * retried task, or while the scheduler cannot be read, and its move is in the side. */
export function tabAfterUpdate(selected: TaskTab, before: Need, after: Need, tabs: readonly TaskTab[]): TaskTab {
  if (after !== before && after !== "agent-idle" && needWaitsOnYou(after)) {
    return openingTab(after, tabs);
  }
  return tabs.includes(selected) ? selected : "overview";
}
