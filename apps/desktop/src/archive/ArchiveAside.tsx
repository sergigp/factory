/** "Last 30 days" tiles, "Where the money went" and "How it works". */
export function ArchiveAside({ project }: { project: string }) {
  return (
    <aside className="archive-aside" aria-label="How it works">
      <h2 className="label">How it works</h2>
      <p className="small muted">
        Tasks closed or cancelled before today move here by themselves. Nothing is deleted: open a task to read its plan, activity and logs. A cancelled task can be copied into a new one.
      </p>
    </aside>
  );
}
