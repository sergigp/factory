/** A big value over a small muted label. */
export function StatTile({ value, label }: { value: string; label: string }) {
  return (
    <div className="stat-tile">
      <strong className="stat-value">{value}</strong> <span className="stat-label">{label}</span>
    </div>
  );
}
