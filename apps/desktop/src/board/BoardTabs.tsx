import { useApp } from "../app/app-context";

/** The "Board" and "Archive" tabs, the screen on show current, with how many tasks need you. */
export function BoardTabs({ needYou, current }: { needYou: number; current: "board" | "archive" }) {
  const app = useApp();
  const tab = (screen: "board" | "archive") => ({
    type: "button" as const,
    className: "screen-tab",
    "aria-current": screen === current ? ("page" as const) : undefined,
    // The current tab goes there too: a task's screen marks the board's.
    onClick: () => app.go({ name: screen }),
  });
  return (
    <nav className="screen-tabs" aria-label="Screens">
      <button {...tab("board")}>
        Board
        {needYou > 0 && <span className="screen-tab-badge">{needYou}</span>}
      </button>
      <button {...tab("archive")}>Archive</button>
    </nav>
  );
}
