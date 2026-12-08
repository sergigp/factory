import type { Clock } from "../api/clock";

/** A clock that says the time it is told, until told another. */
export interface FakeClock extends Clock {
  set(date: Date): void;
}

/** A clock stopped at `date`. */
export function fakeClock(date: Date): FakeClock {
  let current = date;
  return {
    now: () => current,
    set: (next) => {
      current = next;
    },
  };
}
