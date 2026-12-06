import type { Route, Task } from "../api/factory";
import { routeHeading, routeMove } from "./route-text";

/** Whether the task's pull request merges alone or needs a person, and the move that switches it. */
export function RouteSection({ task, onSetRoute, busy, readOnly = false }: { task: Task; onSetRoute: (kind: Route["kind"]) => void; busy: boolean; readOnly?: boolean }) {
  if (task.route === undefined) {
    return null;
  }
  const move = routeMove(task.route);
  return (
    <section className="field" aria-label="Route">
      <h2 className="label">Route</h2>
      <p className="strong">{routeHeading(task.route)}</p>
      {task.route.reasons.length > 0 && (
        <ul className="small">
          {task.route.reasons.map((reason) => (
            <li key={reason}>{reason}</li>
          ))}
        </ul>
      )}
      {task.complexity !== undefined && <p className="small muted">Complexity: {task.complexity}</p>}
      {!readOnly && (
        <button type="button" className="button tiny" disabled={busy} onClick={() => onSetRoute(move.to)}>
          {move.label}
        </button>
      )}
    </section>
  );
}
