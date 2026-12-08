import type { Readiness, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { startPlanning } from "../app/moves";
import type { Autosave } from "../app/use-autosave";
import { MissingItems } from "../board/ProjectNotReady";

/** The card of a backlog task. Planning starts only once the request is saved. */
export function NotStartedCard({ task, readiness, request }: { task: Task; readiness: Readiness; request: Autosave | undefined }) {
  const app = useApp();
  const factory = useFactory();
  const start = async () => {
    if ((await request?.flush()) ?? true) {
      await app.act(() => startPlanning(factory, app.project, task.slug));
    }
  };
  return (
    <section className="card state-card not-started" aria-label="Not started">
      <div className="state-head">
        <div>
          <h2>Not started</h2>
          <p>Shape the request as much as you like. Nothing runs until you start planning.</p>
        </div>
        <button type="button" className="button primary" disabled={!readiness.ready} onClick={() => void start()}>
          Start planning
        </button>
      </div>
      {!readiness.ready && <MissingItems readiness={readiness} />}
    </section>
  );
}
