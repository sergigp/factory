/** A thin bar filled to value / max: role "progressbar" named by `label`, with aria-valuenow, -valuemin 0 and -valuemax. */
export function ProgressBar({ value, max, label }: { value: number; max: number; label: string }) {
  const filled = max > 0 ? Math.min(value / max, 1) : 0;
  return (
    <div className="progress-bar" role="progressbar" aria-label={label} aria-valuenow={value} aria-valuemin={0} aria-valuemax={max}>
      <span style={{ width: `${filled * 100}%` }} />
    </div>
  );
}
