import { useState } from "react";
import type { Archive, ArchiveOutcome, ArchiveSort, ArchivedTask, ProjectBoard } from "../api/factory";
import { useApp } from "../app/app-context";
import { useNow } from "../app/time";
import { useArchive } from "../app/use-archive";
import { useScheduler } from "../app/use-scheduler";
import { PullRequestButton } from "../board/PullRequestButton";
import { TopBar } from "../board/TopBar";
import { boardSections } from "../board/board-sections";
import { dollars } from "../task/usage";
import { FilterChips } from "../ui/FilterChips";
import { GroupedTable, type TableColumn } from "../ui/GroupedTable";
import { OutcomeBadge } from "../ui/OutcomeBadge";
import { SearchField } from "../ui/SearchField";
import { SectionHeader } from "../ui/SectionHeader";
import { TextLink } from "../ui/TextLink";
import { ArchiveAside } from "./ArchiveAside";
import { archiveGroups, archivedHeading, closedDate, groupHeading } from "./archive-groups";
import { tookText } from "./archive-text";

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

const COLUMNS: readonly TableColumn[] = [
  { name: "Task" },
  { name: "Outcome", width: "120px" },
  { name: "PR", width: "96px" },
  { name: "Agent time", width: "112px", hint: "Time agents spent on the task" },
  { name: "Cost", width: "88px", align: "end" },
  { name: "Closed", width: "112px", align: "end" },
  // The "›" of the row under the pointer.
  { name: "", width: "32px" },
];

/** The project's archived tasks: search, chips, sort, groups, "Load older tasks" and the "How it works" note. */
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

  const row = (task: ArchivedTask) => ({
    key: task.slug,
    muted: task.outcome === "cancelled",
    onOpen: () => app.go({ name: "task", slug: task.slug, from: "archive" }),
    cells: [
      <span title={task.description}>{archivedHeading(task)}</span>,
      <OutcomeBadge outcome={task.outcome} />,
      task.pull_request_url === undefined ? "—" : <PullRequestButton url={task.pull_request_url} size="row" />,
      tookText(task.agent_seconds),
      dollars(task.cost_usd),
      closedDate(task.closed_at, now),
      "",
    ],
  });

  return (
    <div className="screen">
      <TopBar projects={projects} project={project} needYou={needYou} scheduler={status} screen="archive" onProject={onProject} />
      <div className="archive">
        <main className="archive-main">
          <SectionHeader
            title="Archive"
            hint={
              <>
                tasks closed or cancelled before today · today&apos;s are on the <TextLink onClick={() => app.go({ name: "board" })}>board</TextLink>
              </>
            }
          />
          <div className="archive-controls">
            <SearchField label="Search the archive" placeholder="Search titles and requests" value={search} onChange={setSearch} />
            <FilterChips
              label="Filter the archive"
              chips={CHIPS.map((chip) => ({ name: chip.name, value: chip.outcome, count: counts === undefined ? undefined : chip.count(counts) }))}
              selected={outcome}
              onSelect={setOutcome}
            />
            <label className="archive-sort muted">
              Sort
              <select className="input" value={sort} onChange={(event) => setSort(sortOf(event.target.value))}>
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
                <GroupedTable
                  label="Archived tasks"
                  columns={COLUMNS}
                  groups={
                    sort === "newest"
                      ? archiveGroups(loaded.value.tasks, now).map((group) => ({
                          key: group.heading,
                          heading: (
                            <>
                              <strong>{group.heading}</strong>
                              {groupHeading(group).slice(group.heading.length)}
                            </>
                          ),
                          rows: group.tasks.map(row),
                        }))
                      : [{ key: sort, rows: loaded.value.tasks.map(row) }]
                  }
                />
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

function sortOf(value: string): ArchiveSort {
  return SORTS.find((option) => option.sort === value)?.sort ?? "newest";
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
