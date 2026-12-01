import { useCallback, useEffect, useMemo, useState } from "react";
import { AppContext, type AppActions, type DialogRequest, type RefusalNotice, type Route } from "./app/app-context";
import { refusalNotice } from "./app/refusal-notice";
import { Messages } from "./app/Messages";
import { useBoard } from "./app/useBoard";
import { Board } from "./board/Board";
import { CancelDialog } from "./dialogs/CancelDialog";
import { CancelledDialog } from "./dialogs/CancelledDialog";
import { NewTaskDialog } from "./dialogs/NewTaskDialog";
import { TaskScreen } from "./task/TaskScreen";
import "./App.css";

const NOTICE_MS = 4000;

function App() {
  const board = useBoard();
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

  if (board.status === "loading") {
    return <p className="pad muted">Loading…</p>;
  }
  if (board.status === "failed") {
    return <p className="pad notice danger">Could not load the board: {board.message}</p>;
  }
  if (!project) {
    return (
      <p className="pad muted">
        The factory is not set up for any repository yet. Run <code>factory init</code> in one.
      </p>
    );
  }

  const dialogTask = dialog && "slug" in dialog ? project.tasks.find((task) => task.slug === dialog.slug) : undefined;
  const selectProject = (name: string) => {
    setProjectName(name);
    setRoute({ name: "board" });
  };

  return (
    <AppContext.Provider value={app}>
      {dialog === null && <Messages />}
      {route.name === "task" ? (
        <TaskScreen key={route.slug} slug={route.slug} tasks={project.tasks} />
      ) : (
        <Board projects={projects} project={project} onProject={selectProject} />
      )}
      {dialog?.name === "new-task" && <NewTaskDialog onClose={closeDialog} />}
      {dialog?.name === "cancel" && dialogTask && <CancelDialog task={dialogTask} onClose={closeDialog} />}
      {dialog?.name === "cancelled" && (
        <CancelledDialog tasks={project.tasks.filter((task) => task.phase === "cancelled")} onClose={closeDialog} />
      )}
    </AppContext.Provider>
  );
}

export default App;
