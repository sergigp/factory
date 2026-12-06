import { useState } from "react";
import type { Archive, ArchiveOutcome, ProjectBoard } from "../api/factory";
import { useApp } from "../app/app-context";
import { useNow } from "../app/time";
import { useArchive } from "../app/useArchive";
import { useScheduler } from "../app/useBoard";
import { PullRequestLink } from "../board/PullRequestLink";
import { TopBarLinks } from "../board/TopBarLinks";
import { SectionHeader } from "../ui/SectionHeader";
import { ArchiveAside } from "./ArchiveAside";
import { archiveGroups, archivedHeading, closedDate, outcomeText } from "./archive-groups";

const CHIPS: readonly { name: string; outcome: ArchiveOutcome | undefined; count(archive: Archive["counts"]): number }[] = [
  { name: "All", outcome: undefined, count: (counts) => counts.all },
  { name: "Merged", outcome: "merged", count: (counts) => counts.merged },
  { name: "Cancelled", outcome: "cancelled", count: (counts) => counts.cancelled },
];

/** The project's archived tasks: search, chips, sort, groups, "Load older tasks" and the "How it works" note. */
export function ArchiveScreen({ projects, onProject }: { projects: ProjectBoard[]; onProject(name: string): void }) {
  const app = useApp();
  const now = useNow();
  const scheduler = useScheduler();
  const [search, setSearch] = useState("");
  const [outcome, setOutcome] = useState<ArchiveOutcome | undefined>(undefined);
  const { loaded, loadingMore, loadMore } = useArchive(app.project, search, outcome, "newest");
  /** The counts last read: the chips keep them while the next read is awaited. */
  const [counts, setCounts] = useState<Archive["counts"] | null>(null);
  if (loaded.status === "loaded" && loaded.value.counts !== counts) {
    setCounts(loaded.value.counts);
  }

  return (
    <div className="screen">
      <header className="topbar">
        <button type="button" className="button" onClick={() => app.go({ name: "board" })}>
          <svg aria-hidden="true" width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" strokeWidth="1.6">
            <path d="M6.5 2l-3 3 3 3" />
          </svg>
          Board
        </button>
        <h1 className="title">Archive</h1>
        <span className="muted">tasks closed or cancelled before today</span>
        <span className="grow" />
        <TopBarLinks projects={projects} current={app.project} scheduler={scheduler.status === "loaded" ? scheduler.value : null} onProject={onProject} />
      </header>
      <div className="archive">
        <main className="archive-main">
          <div className="archive-controls">
            <input
              type="search"
              className="input"
              aria-label="Search the archive"
              placeholder="Search titles and requests"
              value={search}
              onChange={(event) => setSearch(event.target.value)}
            />
            <div className="filters" role="group" aria-label="Filter the archive">
              {CHIPS.map((chip) => (
                <button key={chip.name} type="button" className="filter" aria-pressed={outcome === chip.outcome} onClick={() => setOutcome(chip.outcome)}>
                  {chip.name}
                  {counts !== null && ` ${chip.count(counts)}`}
                </button>
              ))}
            </div>
            <label className="archive-sort muted">
              Sort
              <select className="input" value="newest" onChange={() => undefined}>
                <option value="newest">Newest first</option>
              </select>
            </label>
          </div>
          {loaded.status === "loading" && <p className="muted">Loading…</p>}
          {loaded.status === "failed" && <p className="notice danger">Could not read the archive: {loaded.message}</p>}
          {loaded.status === "loaded" && (
            <>
              {loaded.value.tasks.length === 0 && <p className="muted">{emptyText(search.trim(), outcome, loaded.value)}</p>}
              {archiveGroups(loaded.value.tasks, now).map((group) => (
                <section key={group.heading} aria-label={group.heading}>
                  <SectionHeader title={group.heading} hint={String(group.tasks.length)} />
                  <ul className="card rows">
                    {group.tasks.map((task) => (
                      <li key={task.slug} className="row">
                        <div className="row-main">
                          <button type="button" className="card-title" title={task.description} onClick={() => app.go({ name: "task", slug: task.slug, from: "archive" })}>
                            {archivedHeading(task)}
                          </button>
                        </div>
                        <span className={`ended ${task.outcome}`}>{outcomeText(task.outcome)}</span>
                        <PullRequestLink url={task.pull_request_url} />
                        <span className="row-time">{closedDate(task.closed_at, now)}</span>
                      </li>
                    ))}
                  </ul>
                </section>
              ))}
              {loaded.value.more && (
                <div className="actions">
                  <button type="button" className="button" disabled={loadingMore} onClick={loadMore}>
                    Load older tasks
                  </button>
                </div>
              )}
            </>
          )}
        </main>
        <ArchiveAside project={app.project} />
      </div>
    </div>
  );
}

function emptyText(search: string, outcome: ArchiveOutcome | undefined, archive: Archive): string {
  if (search !== "") {
    return `No archived task matches “${search}”.`;
  }
  if (outcome === undefined || archive.counts.all === 0) {
    return "No archived tasks yet. Tasks closed or cancelled before today show here.";
  }
  return "No archived task ended this way.";
}
