import { useEffect, useState } from "react";
import { factory } from "../api/current-factory";
import { useApp } from "../app/app-context";
import { messageOf, type Loaded } from "../app/useBoard";
import { readTranscript } from "../task/agent-transcript";
import { TranscriptView } from "../task/TranscriptView";
import { Dialog } from "./Dialog";

/** What one agent session wrote, as it is. */
export function LogDialog({ slug, log, onClose }: { slug: string; log: string; onClose(): void }) {
  const app = useApp();
  const [content, setContent] = useState<Loaded<string>>({ status: "loading" });

  useEffect(() => {
    let current = true;
    factory
      .log(app.project, slug, log)
      .then((value) => current && setContent({ status: "loaded", value }))
      .catch((error) => current && setContent({ status: "failed", message: messageOf(error) }));
    return () => {
      current = false;
    };
  }, [app.project, slug, log]);

  return (
    <Dialog
      title="Agent session"
      subtitle={log}
      onClose={onClose}
      footer={
        <>
          <span className="grow" />
          <button type="button" className="button" onClick={onClose}>
            Close
          </button>
        </>
      }
    >
      {content.status === "loading" && <p className="muted">Loading…</p>}
      {content.status === "failed" && <p className="notice danger">{content.message}</p>}
      {content.status === "loaded" && <TranscriptView transcript={readTranscript(content.value.split("\n"))} live={false} />}
      {content.status === "loaded" && (
        <pre className="output log" aria-label={`Log ${log}`}>
          {content.value === "" ? "The session wrote nothing." : content.value}
        </pre>
      )}
    </Dialog>
  );
}
