/** A big value over a small muted label. */
export function StatTile({ value, label }: { value: string; label: string }) {
  return (
    <div>
      {value} {label}
    </div>
  );
}
