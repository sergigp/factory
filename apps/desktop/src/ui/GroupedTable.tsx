import type { ReactNode } from "react";

export interface TableColumn {
  readonly name: string;
  readonly align?: "start" | "end";
}

export interface TableGroup {
  readonly key: string;
  readonly heading?: ReactNode;
  readonly rows: readonly { key: string; cells: readonly ReactNode[] }[];
}

/** A card table: column headers, then each group as a row group under its heading row (none when `heading` is absent). */
export function GroupedTable({ label, columns, groups }: { label: string; columns: readonly TableColumn[]; groups: readonly TableGroup[] }) {
  const alignment = (index: number) => (columns[index]?.align === "end" ? "end" : undefined);
  return (
    <div className="card grouped-table">
      <table aria-label={label}>
        <thead>
          <tr>
            {columns.map((column, index) => (
              <th key={column.name} scope="col" className={alignment(index)}>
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
              <tr key={row.key}>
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
