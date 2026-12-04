import { clock, fullTime } from "../app/time";

/** When something happened, with the full time as its title. */
export function When({ at, now }: { at: string; now: Date }) {
  return (
    <span className="when muted" title={fullTime(at)}>
      {clock(at, now)}
    </span>
  );
}
