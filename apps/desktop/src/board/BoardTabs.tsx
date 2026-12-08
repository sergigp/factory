import { useApp } from "../app/app-context";

/** The "Board" and "Archive" tabs, the board current, with how many tasks need you. */
export function BoardTabs({ needYou }: { needYou: number; current: "board" | "archive" }) {
  const app = useApp();
  return (
    <nav className="screen-tabs" aria-label="Screens">
      <button type="button" className="screen-tab" aria-current="page">
        Board
        {needYou > 0 && <span className="screen-tab-badge">{needYou}</span>}
      </button>
      <button type="button" className="screen-tab" onClick={() => app.go({ name: "archive" })}>
        Archive
      </button>
    </nav>
  );
}
