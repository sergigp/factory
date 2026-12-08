/** Days an ended task stays on the board, today included, before the archive takes it; the factory's `BOARD_DAYS`. */
export const BOARD_DAYS = 3;

/** The local midnight the board's days start at: `BOARD_DAYS - 1` days before today's. */
export function boardStart(now: Date): Date {
  return new Date(now.getFullYear(), now.getMonth(), now.getDate() - (BOARD_DAYS - 1));
}
