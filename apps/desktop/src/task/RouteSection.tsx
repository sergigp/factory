import type { Route, Task } from "../api/factory";

/** Whether the task's pull request merges alone or needs a person, and the move that switches it. */
export function RouteSection(props: { task: Task; onSetRoute: (kind: Route["kind"]) => void; busy: boolean }) {
  void props;
  return <></>;
}
