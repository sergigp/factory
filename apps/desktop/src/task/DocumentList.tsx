import type { DocumentRow, TaskDocument } from "./task-documents";

/** The documents of a task, grouped under small headings, each with its count or state. */
export function DocumentList({ rows, selected, onSelect }: { rows: readonly DocumentRow[]; selected: TaskDocument; onSelect: (document: TaskDocument) => void }) {
  const groups = [...new Set(rows.map((row) => row.group))];
  return (
    <nav className="document-list" aria-label="Documents">
      {groups.map((group) => (
        <section key={group} className="field">
          <h2 className="label">{group}</h2>
          <ul>
            {rows
              .filter((row) => row.group === group)
              .map((row) => (
                <li key={row.id}>
                  <button
                    type="button"
                    className="document-row"
                    aria-current={row.id === selected ? "true" : undefined}
                    disabled={!row.selectable}
                    onClick={() => onSelect(row.id)}
                  >
                    <span>{row.label}</span>
                    {row.count !== undefined && <span className={`small document-count tone-${row.tone ?? "muted"}`}> {row.count}</span>}
                  </button>
                </li>
              ))}
          </ul>
        </section>
      ))}
    </nav>
  );
}
