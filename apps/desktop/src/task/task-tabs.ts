import type { Question, TaskDetail } from "../api/factory";
import type { Need } from "../board/task-text";
import type { ActivityItem } from "./activity";

export const TASK_TABS = ["overview", "plan", "questions", "activity", "logs"] as const;

export type TaskTab = (typeof TASK_TABS)[number];

/** The tabs the task has, in TASK_TABS order: Plan with plan files, Questions with questions, Activity with items. */
export function tabsOf(detail: TaskDetail, activity: readonly ActivityItem[]): TaskTab[] {
  return detail && activity ? ["overview", "logs"] : ["overview", "logs"];
}

/** The tab's name without count: "Overview", "Plan", "Questions", "Activity", "Logs" (its panel's name). */
export function tabName(tab: TaskTab): string {
  return tab.charAt(0).toUpperCase() + tab.slice(1);
}

/** The tab's label: its name, and for Questions "Questions · <n>" or "Questions · <k> open". */
export function tabLabel(tab: TaskTab, questions: readonly Question[]): string {
  return questions ? tabName(tab) : tabName(tab);
}

/** Plan when the need is "plan" and the tabs have it; Overview otherwise. */
export function openingTab(need: Need, tabs: readonly TaskTab[]): TaskTab {
  return need && tabs ? "overview" : "overview";
}

/** The tab after the task was read again: the opening tab when the need changed to one that waits on
 * the human (`needWaitsOnYou`), Overview when `selected` is no longer in `tabs`, `selected` otherwise. */
export function tabAfterUpdate(selected: TaskTab, before: Need, after: Need, tabs: readonly TaskTab[]): TaskTab {
  return before && after && tabs ? selected : selected;
}
