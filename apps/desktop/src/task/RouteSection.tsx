import type { RouteKind, Task } from "../api/factory";
import { InlineCode } from "../ui/InlineCode";
import { routeMove, routeName } from "./route-text";

/** Whether the task's pull request merges alone or needs a person, why, and the move that switches it: none for a route the app does not know. */
export function RouteSection({ task, onSetRoute, busy, readOnly = false }: { task: Task; onSetRoute: (kind: RouteKind) => void; busy: boolean; readOnly?: boolean }) {
  if (task.route === undefined) {
    return null;
  }
  const move = routeMove(task.route);
  return (
    <section className="field route" aria-label="Route">
      <div className="document-head">
        <h2>Route</h2>
        <span className="grow" />
        {!readOnly && move !== undefined && (
          <button type="button" className="button compact" disabled={busy} onClick={() => onSetRoute(move.to)}>
            {move.label}
          </button>
        )}
      </div>
      <dl className="route-facts">
        <div>
          <dt className="label">Merge</dt>
          <dd>
            <span className={`chip route-${task.route.kind}`}>{routeName(task.route.kind)}</span>
            {task.route.set_by_person && <span className="small muted"> set by you</span>}
          </dd>
        </div>
        {task.complexity !== undefined && (
          <div>
            <dt className="label">Complexity</dt>
            <dd>
              <span className="chip">{task.complexity}</span>
            </dd>
          </div>
        )}
      </dl>
      {task.route.reasons.length > 0 && (
        <div className="field">
          <h3 className="label">Why</h3>
          <ul className="reasons">
            {task.route.reasons.map((reason) => (
              <li key={reason}>
                <InlineCode text={reason} />
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}
