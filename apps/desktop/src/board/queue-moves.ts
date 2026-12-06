import type { QueueRow } from "./board-sections";

/** The position "Move up" sends row `index` to: the previous row's; undefined for the first. */
export function moveUpPosition(rows: readonly QueueRow[], index: number): number | undefined {
  return rows[index - 1]?.position;
}

/** The position "Move down" sends row `index` to: the next row's; undefined for the last. */
export function moveDownPosition(rows: readonly QueueRow[], index: number): number | undefined {
  return rows[index + 1]?.position;
}

/** Where the drop line goes on the row dragged over: before it when dragging up, after it when dragging down. */
export function dropLineSide(dragged: number, over: number): "before" | "after" {
  return dragged > over ? "before" : "after";
}
