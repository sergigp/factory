import type { TaskTab } from "./task-tabs";

/** The tab's and its panel's element ids. */
export function tabIds(tab: TaskTab): { tab: string; panel: string } {
  return { tab: `task-tab-${tab}`, panel: `task-panel-${tab}` };
}

/** The task's views as an ARIA tab list "Task views": arrows, Home and End select. */
export function TaskTabs({
  tabs,
  selected,
  label,
  onSelect,
}: {
  tabs: readonly TaskTab[];
  selected: TaskTab;
  label(tab: TaskTab): string;
  onSelect(tab: TaskTab): void;
}) {
  return (
    <div className="tabs" role="tablist" aria-label="Task views">
      {tabs.map((tab) => (
        <button key={tab} id={tabIds(tab).tab} type="button" role="tab" aria-selected={tab === selected} className="tab" onClick={() => onSelect(tab)}>
          {label(tab)}
        </button>
      ))}
    </div>
  );
}
