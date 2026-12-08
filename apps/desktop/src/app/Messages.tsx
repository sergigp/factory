import { useApp } from "./app-context";

/** What the factory refused, in its own words, and passing notices. Shown
 * by the screen, or by the dialog on top of it: a modal hides the rest. */
export function Messages() {
  const app = useApp();
  return (
    <>
      {app.refusal && (
        <div className="refusal" role="alert">
          <div className="grow">
            <p className="strong">{app.refusal.title}</p>
            {app.refusal.detail && <p className="mono small">{app.refusal.detail}</p>}
          </div>
          {app.refusal.detail && (
            <button type="button" className="button compact" onClick={() => void navigator.clipboard?.writeText(app.refusal?.detail ?? "")}>
              Copy
            </button>
          )}
          <button type="button" className="button compact" onClick={app.dismissRefusal}>
            Dismiss
          </button>
        </div>
      )}
      {app.notice && (
        <p className="toast" role="status">
          {app.notice}
        </p>
      )}
    </>
  );
}
