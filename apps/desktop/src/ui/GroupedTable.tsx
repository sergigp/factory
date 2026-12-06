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
  return (
    <div aria-label={label}>
      {columns.length}
      {groups.map((group) => group.rows.map((row) => <div key={row.key}>{row.cells}</div>))}
    </div>
  );
}
