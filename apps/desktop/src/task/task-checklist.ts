export interface ChecklistGroup {
  /** The level 2 heading above the items; undefined for items before any. */
  readonly heading: string | undefined;
  readonly items: readonly { text: string; done: boolean }[];
}

/** The checkbox lines of tasks.md grouped under their "## " headings, empty groups left out. */
export function taskChecklist(markdown: string): ChecklistGroup[] {
  const groups = markdown.split("\n").reduce<ChecklistGroup[]>(
    (read, line) => {
      const heading = /^## +(.*)$/.exec(line)?.[1];
      if (heading !== undefined) {
        return [...read, { heading: heading.trim(), items: [] }];
      }
      const box = /^\s*[-*] \[([ xX])\] ?(.*)$/.exec(line) ?? undefined;
      const last = read[read.length - 1];
      if (box === undefined || last === undefined) {
        return read;
      }
      return [...read.slice(0, -1), { ...last, items: [...last.items, { text: box[2] ?? "", done: box[1] !== " " }] }];
    },
    [{ heading: undefined, items: [] }],
  );
  return groups.filter((group) => group.items.length > 0);
}
