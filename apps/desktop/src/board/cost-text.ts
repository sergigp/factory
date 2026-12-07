/** "$9.40"; undefined when null, 0 or absent. */
export function costText(usd: number | null | undefined): string | undefined {
  return usd ? `$${usd.toFixed(2)}` : undefined;
}

/** "21 m · $9.40": the agent's time and the cost, whichever are known; undefined when neither is. */
export function spentText(running: string | undefined, usd: number | null | undefined): string | undefined {
  const parts = [running, costText(usd)].filter((part) => part !== undefined);
  return parts.length > 0 ? parts.join(" · ") : undefined;
}
