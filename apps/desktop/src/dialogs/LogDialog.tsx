import { useEffect, useState } from "react";
import { factory } from "../api/current-factory";
import { useApp } from "../app/app-context";
import { readTranscript } from "../task/agent-transcript";
import { TranscriptView } from "../task/TranscriptView";
import { Dialog } from "./Dialog";

/** Where following the log stands: nothing read yet, reading, read to its
 * end, or failed. */
type Following = { status: "loading" } | { status: "reading" } | { status: "ended" } | { status: "failed"; message: string };

/** What one agent session wrote, as a transcript, followed as it is
 * written. */
export function LogDialog({ slug, log, onClose }: { slug: string; log: string; onClose(): void }) {
  const app = useApp();
  const [lines, setLines] = useState<string[]>([]);
  const [following, setFollowing] = useState<Following>({ status: "loading" });
  const [raw, setRaw] = useState(false);

  useEffect(
    () =>
      factory.followLog(app.project, slug, log, {
        line: (text) => {
          setLines((read) => [...read, text]);
          setFollowing((current) => (current.status === "loading" ? { status: "reading" } : current));
        },
        end: () => setFollowing({ status: "ended" }),
        fail: (message) => setFollowing({ status: "failed", message }),
      }),
    [app.project, slug, log],
  );

  return (
    <Dialog
      title="Agent session"
      subtitle={log}
      onClose={onClose}
      footer={
        <>
          <button type="button" className="button" aria-pressed={raw} onClick={() => setRaw(!raw)}>
            Raw
          </button>
          <span className="grow" />
          <button type="button" className="button" onClick={onClose}>
            Close
          </button>
        </>
      }
    >
      {following.status === "loading" && <p className="muted">Loading…</p>}
      {following.status === "reading" && <p className="live">Live</p>}
      {following.status === "failed" && <p className="notice danger">{following.message}</p>}
      {following.status === "ended" && lines.length === 0 && <p className="muted">The session wrote nothing.</p>}
      {(following.status === "reading" || following.status === "ended") &&
        lines.length > 0 &&
        (raw ? (
          <pre className="output log" aria-label={`Log ${log}`}>
            {lines.join("\n")}
          </pre>
        ) : (
          <TranscriptView transcript={readTranscript(lines)} live={following.status === "reading"} />
        ))}
    </Dialog>
  );
}
