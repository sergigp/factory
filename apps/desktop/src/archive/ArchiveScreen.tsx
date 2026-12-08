import { useState } from "react";
import type { Archive, ArchiveOutcome, ArchiveSort, ArchivedTask, ProjectBoard } from "../api/factory";
import { useApp } from "../app/app-context";
import { useNow } from "../app/time";
import { useArchive } from "../app/use-archive";
import { useScheduler } from "../app/use-scheduler";
import { DoneRow } from "../board/DoneRow";
import { TopBar } from "../board/TopBar";
import { boardSections } from "../board/board-sections";
import { FilterChips } from "../ui/FilterChips";
import { SearchField } from "../ui/SearchField";
import { SectionHeader } from "../ui/SectionHeader";
import { TextLink } from "../ui/TextLink";
import { ArchiveAside } from "./ArchiveAside";
import { archiveGroups, archivedHeading, groupHeading } from "./archive-groups";

const CHIPS: readonly { name: string; outcome: ArchiveOutcome | undefined; count: (archive: Archive["counts"]) => number }[] = [
  { name: "All", outcome: undefined, count: (counts) => counts.all },
  { name: "Merged", outcome: "merged", count: (counts) => counts.merged },
  { name: "Cancelled", outcome: "cancelled", count: (counts) => counts.cancelled },
];

const SORTS: readonly { name: string; sort: ArchiveSort }[] = [
  { name: "Newest first", sort: "newest" },
  { name: "Most expensive", sort: "cost" },
  { name: "Longest", sort: "longest" },
];

/** The project's archived tasks: search, chips, sort, groups and "Load older tasks". */
export function ArchiveScreen({ projects, project, onProject }: { projects: ProjectBoard[]; project: ProjectBoard; onProject: (name: string) => void }) {
  const app = useApp();
  const now = useNow();
  const scheduler = useScheduler();
  const status = scheduler.status === "loaded" ? scheduler.value : undefined;
  const needYou = boardSections(project.tasks, project.name, status, now).needsYou.length;
  const [search, setSearch] = useState("");
  const [outcome, setOutcome] = useState<ArchiveOutcome | undefined>(undefined);
  const [sort, setSort] = useState<ArchiveSort>("newest");
  const { loaded, loadingMore, loadMore } = useArchive(app.project, search, outcome, sort);
  /** The counts last read and their project: the chips keep them while the project's next read is awaited. */
  const [lastCounts, setLastCounts] = useState<{ project: string; counts: Archive["counts"] }>();
  if (loaded.status === "loaded" && (lastCounts?.counts !== loaded.value.counts || lastCounts.project !== app.project)) {
    setLastCounts({ project: app.project, counts: loaded.value.counts });
  }
  const counts = lastCounts?.project === app.project ? lastCounts.counts : undefined;

  const row = (task: ArchivedTask) => (
    <DoneRow
      key={task.slug}
      phase={task.outcome === "cancelled" ? "cancelled" : "closed"}
      title={<ArchivedTitle task={task} onOpen={() => app.go({ name: "task", slug: task.slug, from: "archive" })} />}
      agentSeconds={task.agent_seconds}
      costUsd={task.cost_usd}
      outcome={task.outcome}
      endedAt={task.closed_at}
      pullRequestUrl={task.pull_request_url}
      now={now}
    />
  );
  const groups =
    sort === "newest"
      ? archiveGroups(loaded.status === "loaded" ? loaded.value.tasks : [], now).map((group) => ({
          key: group.heading,
          heading: (
            <>
              <strong>{group.heading}</strong>
              {groupHeading(group).slice(group.heading.length)}
            </>
          ),
          tasks: group.tasks,
        }))
      : [{ key: sort, heading: undefined, tasks: loaded.status === "loaded" ? loaded.value.tasks : [] }];

  return (
    <div className="screen">
      <TopBar projects={projects} project={project} needYou={needYou} scheduler={status} screen="archive" onProject={onProject} />
      <div className="archive">
        <main className="archive-main">
          <SectionHeader title="Archive" />
          <div className="archive-controls">
            <SearchField label="Search the archive" placeholder="Search titles and requests" value={search} onChange={setSearch} />
            <FilterChips
              label="Filter the archive"
              chips={CHIPS.map((chip) => ({ name: chip.name, value: chip.outcome, count: counts === undefined ? undefined : chip.count(counts) }))}
              selected={outcome}
              onSelect={setOutcome}
            />
            <label className="archive-sort">
              <span className="muted">Sort</span>
              <select className="button compact select" value={sort} onChange={(event) => setSort(sortOf(event.target.value))}>
                {SORTS.map((option) => (
                  <option key={option.sort} value={option.sort}>
                    {option.name}
                  </option>
                ))}
              </select>
            </label>
          </div>
          {loaded.status === "loading" && <p className="muted">Loading…</p>}
          {loaded.status === "failed" && <p className="notice danger">Could not read the archive: {loaded.message}</p>}
          {loaded.status === "loaded" && (
            <>
              {loaded.value.tasks.length === 0 && <p className="muted">{emptyText(search.trim(), outcome, loaded.value)}</p>}
              {loaded.value.tasks.length > 0 && (
                <section className="card done-groups" aria-label="Archived tasks">
                  {groups.map((group) => (
                    <section key={group.key} className="done-group" aria-label={group.heading === undefined ? undefined : group.key}>
                      {group.heading !== undefined && <h3 className="done-group-heading">{group.heading}</h3>}
                      <ul className="rows done-rows">{group.tasks.map(row)}</ul>
                    </section>
                  ))}
                </section>
              )}
              {loaded.value.more && (
                <div className="actions">
                  <TextLink disabled={loadingMore} onClick={loadMore}>
                    Load older tasks
                  </TextLink>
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

/** "#12 Pin todos" as the board writes a title: the number muted, the title underlined under the pointer; opens the task. */
function ArchivedTitle({ task, onOpen }: { task: ArchivedTask; onOpen: () => void }) {
  return (
    <button type="button" className="card-title" title={task.description} onClick={onOpen}>
      {task.number !== undefined && (
        <>
          <span className="muted">#{task.number}</span>{" "}
        </>
      )}
      {archivedHeading(task)}
    </button>
  );
}

function sortOf(value: string): ArchiveSort {
  return SORTS.find((option) => option.sort === value)?.sort ?? "newest";
}

function emptyText(search: string, outcome: ArchiveOutcome | undefined, archive: Archive): string {
  if (search !== "") {
    return `No archived task matches “${search}”.`;
  }
  if (outcome === undefined || archive.counts.all === 0) {
    return "No archived tasks yet. Tasks closed or cancelled more than 3 days ago show here.";
  }
  return "No archived task ended this way.";
}
