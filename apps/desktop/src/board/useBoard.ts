import { useEffect, useState } from "react";
import { onBoardChanged, showBoard, type Board } from "../api/board";

export type BoardState =
  | { status: "loading" }
  | { status: "failed"; message: string }
  | { status: "loaded"; board: Board };

/** The board, kept up to date as tasks change on disk. */
export function useBoard(): BoardState {
  const [state, setState] = useState<BoardState>({ status: "loading" });

  useEffect(() => {
    let current = true;
    const load = () =>
      showBoard()
        .then((board) => current && setState({ status: "loaded", board }))
        .catch(
          (error) => current && setState({ status: "failed", message: String(error) }),
        );

    load();
    const stop = onBoardChanged(load);
    return () => {
      current = false;
      stop();
    };
  }, []);

  return state;
}
