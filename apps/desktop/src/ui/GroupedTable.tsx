import type { HTMLAttributes, ReactNode } from "react";

export interface TableColumn {
  readonly name: string;
  readonly align?: "start" | "end";
  /** Fixed width, a CSS length; the column without one takes the rest. */
  readonly width?: string;
  /** The header's tooltip. */
  readonly hint?: string;
}

export interface TableRow {
  readonly key: string;
  readonly cells: readonly ReactNode[];
  /** Opens what the row stands for: the row is focusable, a click or Enter on it calls this. */
  readonly onOpen?: () => void;
  /** Muted title, for a row that ended without its outcome. */
  readonly muted?: boolean;
}

export interface TableGroup {
  readonly key: string;
  readonly heading?: ReactNode;
  readonly rows: readonly TableRow[];
}

/** A card table: column headers, then each group as a row group under its heading row (none when `heading` is absent). */
export function GroupedTable({ label, columns, groups }: { label: string; columns: readonly TableColumn[]; groups: readonly TableGroup[] }) {
  const alignment = (index: number) => (columns[index]?.align === "end" ? "end" : undefined);
  return (
    <div className="card grouped-table">
      <table aria-label={label}>
        <colgroup>
          {columns.map((column) => (
            <col key={column.name} style={{ width: column.width }} />
          ))}
        </colgroup>
        <thead>
          <tr>
            {columns.map((column, index) => (
              <th key={column.name} scope="col" className={alignment(index)} title={column.hint}>
                {column.name}
              </th>
            ))}
          </tr>
        </thead>
        {groups.map((group) => (
          <tbody key={group.key}>
            {group.heading !== undefined && (
              <tr className="group-row">
                <th scope="rowgroup" colSpan={columns.length}>
                  {group.heading}
                </th>
              </tr>
            )}
            {group.rows.map((row) => (
              <tr key={row.key} className={rowClass(row)} {...opening(row.onOpen)}>
                {row.cells.map((cell, index) => (
                  <td key={columns[index]?.name} className={alignment(index)}>
                    {cell}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        ))}
      </table>
    </div>
  );
}

function rowClass(row: TableRow): string {
  return [row.onOpen !== undefined && "openable", row.muted === true && "muted-row"].filter(Boolean).join(" ");
}

/** What makes a row open what it stands for; a click or Enter on a link or button inside it is theirs. */
function opening(onOpen: (() => void) | undefined): HTMLAttributes<HTMLTableRowElement> {
  if (onOpen === undefined) {
    return {};
  }
  return {
    tabIndex: 0,
    onClick: (event) => {
      if (!(event.target instanceof Element && event.target.closest("a, button"))) {
        onOpen();
      }
    },
    onKeyDown: (event) => {
      if (event.key === "Enter" && event.target === event.currentTarget) {
        onOpen();
      }
    },
  };
}
