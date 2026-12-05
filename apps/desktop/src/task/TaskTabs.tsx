import type { KeyboardEvent } from "react";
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
  const onKeyDown = (event: KeyboardEvent) => {
    const next = tabByKey(tabs, selected, event.key);
    if (next !== undefined) {
      event.preventDefault();
      onSelect(next);
      document.getElementById(tabIds(next).tab)?.focus();
    }
  };

  return (
    <div className="tabs" role="tablist" aria-label="Task views" onKeyDown={onKeyDown}>
      {tabs.map((tab) => (
        <button
          key={tab}
          id={tabIds(tab).tab}
          type="button"
          role="tab"
          aria-selected={tab === selected}
          aria-controls={tabIds(tab).panel}
          tabIndex={tab === selected ? 0 : -1}
          className="tab"
          onClick={() => onSelect(tab)}
        >
          {label(tab)}
        </button>
      ))}
    </div>
  );
}

/** The tab a key moves to from `selected`: the next or previous one, wrapping, or the first or last. */
function tabByKey(tabs: readonly TaskTab[], selected: TaskTab, key: string): TaskTab | undefined {
  const place = tabs.indexOf(selected);
  switch (key) {
    case "ArrowRight":
      return tabs[(place + 1) % tabs.length];
    case "ArrowLeft":
      return tabs[(place - 1 + tabs.length) % tabs.length];
    case "Home":
      return tabs[0];
    case "End":
      return tabs[tabs.length - 1];
    default:
      return undefined;
  }
}
