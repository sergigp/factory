import type { Readiness } from "../api/factory";

/** Above the board of a project that is not ready: what it misses. */
export function ProjectNotReady({ readiness }: { readiness: Readiness }) {
  if (readiness.ready) {
    return null;
  }
  return (
    <div className="notice warning" role="alert">
      <p className="strong">This project is not ready: nothing can start in it until it is.</p>
      <MissingItems readiness={readiness} />
    </div>
  );
}

/** What a project misses to be ready, one item a line. */
export function MissingItems({ readiness }: { readiness: Readiness }) {
  return (
    <ul className="missing">
      {readiness.missing.map((item) => (
        <li key={item}>{item}</li>
      ))}
    </ul>
  );
}
