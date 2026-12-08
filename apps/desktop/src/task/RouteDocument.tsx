import { useState } from "react";
import { Refusal, type RouteKind, type Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { RouteSection } from "./RouteSection";

/** The Route document: the route and the move that switches it. A route the
 * factory keeps human is an answer, said in passing, not an error. */
export function RouteDocument({ task }: { task: Task }) {
  const app = useApp();
  const factory = useFactory();
  const [busy, setBusy] = useState(false);
  const readOnly = task.archived === true || task.phase === "unknown" || task.phase === "closed" || task.phase === "cancelled";

  const setRoute = async (kind: RouteKind) => {
    setBusy(true);
    try {
      await factory.setRoute(app.project, task.slug, kind);
    } catch (error) {
      if (error instanceof Refusal && error.code === "human-route-required") {
        app.notify(error.message);
      } else {
        await app.act(() => {
          throw error;
        });
      }
    } finally {
      setBusy(false);
    }
  };

  return <RouteSection task={task} onSetRoute={(kind) => void setRoute(kind)} busy={busy} readOnly={readOnly} />;
}
