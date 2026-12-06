import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AppContext, type AppActions, type DialogRequest, type RefusalNotice, type Route } from "./app/app-context";
import { waitingNotifier } from "./app/current-notifier";
import type { WaitingNotifier } from "./app/waiting-notifier";
import { refusalNotice } from "./app/refusal-notice";
import { Messages } from "./app/Messages";
import type { ProjectBoard } from "./api/factory";
import { useBoard, type Loaded } from "./app/useBoard";
import { ArchiveScreen } from "./archive/ArchiveScreen";
import { Board } from "./board/Board";
import { CancelDialog } from "./dialogs/CancelDialog";
import { LogDialog } from "./dialogs/LogDialog";
import { NewTaskDialog } from "./dialogs/NewTaskDialog";
import { QueueDialog } from "./dialogs/QueueDialog";
import { SettingsDialog } from "./dialogs/SettingsDialog";
import { TaskScreen } from "./task/TaskScreen";
import "./App.css";

const NOTICE_MS = 4000;

/** The app. `notifier` tells of tasks waiting on the human: the desktop
 * app's own by default, none in a browser. */
function App({ notifier = waitingNotifier }: { notifier?: WaitingNotifier | null }) {
  const board = useBoard();
  /** The board as last rendered, for the notification clicks: their
   * listener is registered once. */
  const boardRef = useRef(board);
  useEffect(() => {
    boardRef.current = board;
  }, [board]);
  const [projectName, setProjectName] = useState<string | null>(null);
  const [route, setRoute] = useState<Route>({ name: "board" });
  const [dialog, setDialog] = useState<DialogRequest | null>(null);
  const [refusal, setRefusal] = useState<RefusalNotice | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    if (notice === null) {
      return;
    }
    const timer = setTimeout(() => setNotice(null), NOTICE_MS);
    return () => clearTimeout(timer);
  }, [notice]);

  /** A click on a notification opens its task, or its project's board,
   * whatever was on screen, unless the board no longer lists its project. */
  useEffect(
    () =>
      notifier?.start(({ project, task }) => {
        const current = boardRef.current;
        if (current.status === "loaded" && !current.value.some((candidate) => candidate.name === project)) {
          setNotice(`${project} is no longer on the board.`);
          return;
        }
        setProjectName(project);
        setRefusal(null);
        setDialog(null);
        setRoute(task === null ? { name: "board" } : { name: "task", slug: task });
      }),
    [notifier],
  );

  const projects = board.status === "loaded" ? board.value : [];
  const project = projects.find((candidate) => candidate.name === projectName) ?? projects[0];

  const act = useCallback(async (move: () => Promise<unknown>) => {
    try {
      await move();
      setRefusal(null);
      return true;
    } catch (error) {
      setRefusal(refusalNotice(error));
      return false;
    }
  }, []);

  /** A refusal belongs to where it happened: it does not follow the human
   * into or out of a dialog. */
  const showDialog = useCallback((request: DialogRequest | null) => {
    setRefusal(null);
    setDialog(request);
  }, []);
  const closeDialog = useCallback(() => showDialog(null), [showDialog]);

  const app = useMemo<AppActions>(
    () => ({
      project: project?.name ?? "",
      go: setRoute,
      show: showDialog,
      act,
      notify: setNotice,
      refusal,
      dismissRefusal: () => setRefusal(null),
      notice,
    }),
    [project?.name, act, showDialog, refusal, notice],
  );

  const dialogTask = dialog && "slug" in dialog ? project?.tasks.find((task) => task.slug === dialog.slug) : undefined;
  const selectProject = (name: string) => {
    setProjectName(name);
    setRoute({ name: "board" });
  };

  return (
    <AppContext.Provider value={app}>
      {project ? (
        <>
          {dialog === null && <Messages />}
          {route.name === "task" ? (
            <TaskScreen key={route.slug} slug={route.slug} project={project} from={route.from} />
          ) : route.name === "archive" ? (
            <ArchiveScreen projects={projects} onProject={setProjectName} />
          ) : (
            <Board projects={projects} project={project} onProject={selectProject} />
          )}
          {dialog?.name === "new-task" && <NewTaskDialog copy={dialog.copy} onClose={closeDialog} />}
          {dialog?.name === "cancel" && dialogTask && <CancelDialog task={dialogTask} onClose={closeDialog} />}
          {dialog?.name === "log" && <LogDialog slug={dialog.slug} log={dialog.log} onClose={closeDialog} />}
          {dialog?.name === "queue" && <QueueDialog projects={projects} onClose={closeDialog} />}
        </>
      ) : (
        <NoBoard board={board} onSettings={() => showDialog({ name: "settings" })} />
      )}
      {dialog?.name === "settings" && <SettingsDialog onClose={closeDialog} />}
    </AppContext.Provider>
  );
}

/** What stands in the board's place while there is none to show. The
 * settings stay within reach: a wrong server address is fixed there. */
function NoBoard({ board, onSettings }: { board: Loaded<ProjectBoard[]>; onSettings(): void }) {
  if (board.status === "loading") {
    return <p className="pad muted">Loading…</p>;
  }
  return (
    <div className="pad stack">
      {board.status === "failed" ? (
        <p className="notice danger">Could not load the board: {board.message}</p>
      ) : (
        <p className="muted">
          The factory is not set up for any repository yet. Run <code>factory init</code> in one.
        </p>
      )}
      <div className="actions">
        <button type="button" className="button" onClick={onSettings}>
          Settings
        </button>
      </div>
    </div>
  );
}

export default App;
