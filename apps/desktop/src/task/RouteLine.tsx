import type { Task } from "../api/factory";
import { routeHeading } from "./route-text";

/** "Route · Needs a person · above your auto-merge level", for a task that has one. */
export function RouteLine({ task }: { task: Task }) {
  if (task.route === undefined) {
    return null;
  }
  return (
    <p className="small route-line">
      <span className="muted">Route · </span>
      <span className="strong">{routeHeading(task.route)}</span>
      {task.route.reasons.length > 0 && <span className="muted">{` · ${task.route.reasons.join("; ")}`}</span>}
    </p>
  );
}
