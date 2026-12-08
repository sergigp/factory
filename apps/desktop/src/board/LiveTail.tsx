import { useLiveTail } from "../app/use-live-tail";

/** The last tool calls and messages of a running agent, one line each, with
 * a cursor after the last; nothing until there is a line. */
export function LiveTail({ project, slug, log }: { project: string; slug: string; log: string }) {
  const lines = useLiveTail(project, slug, log);
  if (lines.length === 0) {
    return null;
  }
  return (
    <ul className="live-tail" aria-label="Live tail">
      {lines.map((line, index) => (
        <li key={index}>
          {line}
          {index === lines.length - 1 && <span className="live-tail-cursor" aria-hidden="true" />}
        </li>
      ))}
    </ul>
  );
}
