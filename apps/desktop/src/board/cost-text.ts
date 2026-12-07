/** "$9.40"; undefined when null, 0 or absent. */
export function costText(usd: number | null | undefined): string | undefined {
  return usd ? `$${usd.toFixed(2)}` : undefined;
}
