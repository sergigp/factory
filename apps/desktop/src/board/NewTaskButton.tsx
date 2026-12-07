import { useApp } from "../app/app-context";

/** "+ New task", the primary button of every top bar. */
export function NewTaskButton() {
  const app = useApp();
  return (
    <button type="button" className="button primary" onClick={() => app.show({ name: "new-task" })}>
      <svg aria-hidden="true" width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" strokeWidth="1.8">
        <path d="M5 1v8M1 5h8" />
      </svg>
      New task
    </button>
  );
}
