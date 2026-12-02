import type { Readiness } from "../api/factory";

/** Above the board of a project that is not ready: what it misses. */
export function ProjectNotReady({ readiness }: { readiness: Readiness }) {
  if (readiness.ready) {
    return null;
  }
  return (
    <div className="notice warning" role="alert">
      <p className="strong">This project is not ready: nothing can start in it until it is.</p>
      <ul className="missing">
        {readiness.missing.map((item) => (
          <li key={item}>{item}</li>
        ))}
      </ul>
    </div>
  );
}
