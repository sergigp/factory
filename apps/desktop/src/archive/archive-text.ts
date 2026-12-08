/** "—", "<1 m", "40 m", "3 h 10 m", "4 h 05 m". */
export function tookText(seconds: number | undefined): string {
  if (seconds === undefined || seconds === 0) {
    return "—";
  }
  if (seconds < 60) {
    return "<1 m";
  }
  const minutes = Math.floor(seconds / 60);
  const hours = Math.floor(minutes / 60);
  return hours === 0 ? `${minutes} m` : `${hours} h ${String(minutes % 60).padStart(2, "0")} m`;
}

/** "$897", "$1,204": whole, rounded. */
export function wholeDollars(usd: number): string {
  return `$${Math.round(usd).toLocaleString("en-US")}`;
}
