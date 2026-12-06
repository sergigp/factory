import { useState } from "react";
import { timeOfDay } from "../app/time";
import { useActivity } from "../app/useActivity";
import { ACTIVITY_FILTERS, activityRow, matchesFilter, type ActivityFilter } from "./activity-rows";
import { phaseLabel } from "./task-text";

/** The project's activity, newest first, with its filters and "Earlier activity ▸". */
export function ActivityColumn({ project }: { project: string }) {
  const feed = useActivity(project);
  const [filter, setFilter] = useState<ActivityFilter>("all");
  const entries = feed.loaded.status === "loaded" ? feed.loaded.value.filter((entry) => matchesFilter(entry, filter)) : [];

  return (
    <section className="activity-column" aria-label="Activity">
      <div className="activity-head">
        <h2>Activity</h2>
        <span className="hint">today</span>
      </div>
      <div className="filters" role="group" aria-label="Filter the activity">
        {ACTIVITY_FILTERS.map(({ filter: name, label }) => (
          <button key={name} type="button" className="filter" aria-pressed={filter === name} onClick={() => setFilter(name)}>
            {label}
          </button>
        ))}
      </div>
      {feed.loaded.status === "loading" && <p className="muted">Loading…</p>}
      {feed.loaded.status === "failed" && <p className="notice danger">Could not read the activity: {feed.loaded.message}</p>}
      {feed.loaded.status === "loaded" && feed.loaded.value.length === 0 && <p className="muted">No activity yet.</p>}
      {feed.loaded.status === "loaded" && feed.loaded.value.length > 0 && entries.length === 0 && <p className="muted">Nothing for this filter.</p>}
      {entries.length > 0 && (
        <ol className="feed" aria-label="Activity feed">
          {entries.map((entry) => {
            const row = activityRow(entry);
            return (
              <li key={JSON.stringify(entry)}>
                <span className="feed-time">{timeOfDay(row.at)}</span>
                <span className="feed-text">
                  <strong>{row.title}</strong> {row.what}
                  {row.phase !== undefined && <span className={`phase-${row.phase}`}> {phaseLabel(row.phase)}</span>}
                </span>
              </li>
            );
          })}
        </ol>
      )}
      {feed.hasEarlier && (
        <button type="button" className="link-button" onClick={feed.loadEarlier}>
          Earlier activity ▸
        </button>
      )}
    </section>
  );
}
