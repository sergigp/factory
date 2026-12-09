import { useState } from "react";
import { useApp } from "../app/app-context";
import { clock, fullTime, useNow } from "../app/time";
import { useActivity } from "../app/use-activity";
import { ACTIVITY_FILTERS, activityRow, matchesFilter, type ActivityFilter } from "./activity-rows";
import { PhaseBadge } from "../ui/PhaseBadge";
import { PhaseMove } from "../ui/PhaseMove";
import { TextLink } from "../ui/TextLink";

/** The project's activity, newest first, with its filters and "Earlier activity ▸". */
export function ActivityColumn({ project }: { project: string }) {
  const app = useApp();
  const now = useNow();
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
                <button type="button" className="feed-row" title={row.title} onClick={() => app.go({ name: "task", slug: entry.task })}>
                  <span className="feed-time" title={fullTime(row.at)}>{clock(row.at, now)}</span>{" "}
                  <span className="feed-number">{row.number !== undefined && `#${row.number}`}</span>
                  {row.number !== undefined && " "}
                  <span className="feed-text">
                    {row.what.kind === "move" ? (
                      <>
                        <PhaseMove from={row.what.from} to={row.what.to} />
                        {row.what.note !== undefined && <span className={row.what.tone === "plain" ? "muted" : `feed-tone-${row.what.tone}`}> {row.what.note}</span>}
                      </>
                    ) : (
                      <>
                        <span className={`feed-tone-${row.what.tone}`}>
                        {row.what.parts.map((part, index) => (typeof part === "string" ? part : <PhaseBadge key={index} phase={part.phase} />))}
                      </span>
                      </>
                    )}
                  </span>
                </button>
              </li>
            );
          })}
        </ol>
      )}
      {feed.hasEarlier && (
        <TextLink onClick={feed.loadEarlier}>
          Earlier activity ▸
        </TextLink>
      )}
    </section>
  );
}
