import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { readMore, type Transcript } from "../task/agent-transcript";
import { TranscriptView } from "../task/TranscriptView";
import { Dialog } from "./Dialog";

/** Where following the log stands: nothing read yet, reading, read to its
 * end, or failed. */
type Following = { status: "loading" } | { status: "reading" } | { status: "ended" } | { status: "failed"; message: string };

/** How close to its bottom a log scrolled by the user still counts as
 * showing the newest line. */
const BOTTOM_SLACK_PX = 8;

/** What one agent session wrote, as a transcript, followed as it is
 * written. */
export function LogDialog({ slug, log, onClose }: { slug: string; log: string; onClose: () => void }) {
  const app = useApp();
  const factory = useFactory();
  const [lines, setLines] = useState<string[]>([]);
  // Read as the lines come, so a long log is not read again for each line.
  const [transcript, setTranscript] = useState<Transcript>({ summary: undefined, entries: [] });
  const [following, setFollowing] = useState<Following>({ status: "loading" });
  const [raw, setRaw] = useState(false);
  const view = useRef<HTMLDivElement>(null);
  /** Whether the newest line is in view: false once the user scrolled up. */
  const atNewest = useRef(true);

  useLayoutEffect(() => {
    if (view.current && atNewest.current) {
      view.current.scrollTop = view.current.scrollHeight;
    }
  }, [lines, raw]);

  useEffect(
    () =>
      factory.followLog(app.project, slug, log, {
        line: (text) => {
          setLines((read) => [...read, text]);
          setTranscript((read) => readMore(read, [text]));
          setFollowing((current) => (current.status === "loading" ? { status: "reading" } : current));
        },
        end: () => setFollowing({ status: "ended" }),
        fail: (message) => setFollowing({ status: "failed", message }),
      }),
    [factory, app.project, slug, log],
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
      {lines.length > 0 && (
        <div
          ref={view}
          className="log-view"
          role="log"
          aria-label="Session log"
          onScroll={(event) => {
            const { scrollTop, clientHeight, scrollHeight } = event.currentTarget;
            atNewest.current = scrollTop + clientHeight >= scrollHeight - BOTTOM_SLACK_PX;
          }}
        >
          {raw ? (
            <pre className="output log" aria-label={`Log ${log}`}>
              {lines.join("\n")}
            </pre>
          ) : (
            <TranscriptView transcript={transcript} live={following.status === "reading"} />
          )}
        </div>
      )}
    </Dialog>
  );
}
