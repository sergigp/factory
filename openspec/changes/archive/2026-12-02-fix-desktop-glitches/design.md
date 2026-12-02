# Design

## Review

- New task dialog keeps the refused-planning case in the dialog (an added state that retries only `plan`), not closing it and moving the refusal to the board banner: the user's choice (1b).
- `addTask` only adds; the dialog plans in the same `act`, recording the added task when planning is refused, not `addTask(…, start)`: the dialog must know the add went through to switch state. The two `moves.test.ts` tests of the combined move are dropped; the dialog tests cover them.
- In the added state the form submits through "Start planning" (Enter plans, never re-adds), and it is disabled while planning is asked: found by the audit.
- Cancel notice uses `task.branch` only, dropping the `?? task.slug` fallback: the factory reports a branch exactly while the task has one.
- Unlisted-project click: checked only when the board is loaded; while it loads or has failed, the click behaves as today (the project may well be listed once read). Said with the passing notice, not the refusal banner.
- Public types and ports: none new. `addTask` loses its `start` parameter; `App` takes an optional `notifier` (defaults to the real one) so tests click notifications through a hand-written fake, not `vi.mock`. Test-only `FakeFactory.allow(verb)` lifts a refusal.
- HTTP API, CLI, stored files: none.
- Out of scope: confirmation for "Remove record", coalescing the notifier's board reads, session outcomes over HTTP (all left as they are, see the investigation).
- Assumption: the native shell still brings the window forward on every click; only the page's handling changes.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Types & Signatures

```ts
// apps/desktop/src/app/moves.ts
export async function addTask(project: string, description: string, slug: string | null): Promise<Task>;
```

```tsx
// apps/desktop/src/dialogs/NewTaskDialog.tsx
// The task added whose planning was refused; null until then.
const [added, setAdded] = useState<Task | null>(null);
```

```tsx
// apps/desktop/src/App.tsx
export default function App({ notifier = waitingNotifier }: { notifier?: WaitingNotifier | null }): JSX.Element;
// The board as last rendered, read by the notification click handler (registered once).
const boardRef = useRef(board);
```

```ts
// apps/desktop/src/api/fake-factory.ts (FakeFactory, test-only)
/** Calls of `verb` go through again. */
allow(verb: Verb): void;
```

```ts
// apps/desktop/src/test-support/fake-notifier.ts
/** A notifier whose clicks the test makes. */
export function fakeNotifier(): { notifier: WaitingNotifier; click(target: TaskTarget): void };
```

```tsx
// apps/desktop/src/test-support/render-app.tsx
export async function renderApp(user?: UserEvent, notifier?: WaitingNotifier): Promise<UserEvent>;
```

## Call Stack

- "Add and start planning": `add(true)` → `app.act(async () => { task = await addTask(project, description, slug); await startPlanning(project, task.slug).catch(e => { setAdded(task); throw e }) })` → ok: `onClose()` / add refused: stays as today / plan refused: added state (refusal shown by `act`).
- Added state "Start planning" (click or Enter, the form's submit): `plan(added)` → `setBusy(true)` → `app.act(() => startPlanning(project, added.slug))` → `setBusy(false)` → ok: `onClose()` / refused: stays (refusal shown by `act`).
- Notification click: `notifier.start(open)` → `open({ project, task })` → `boardRef.current` loaded and has no `project` → `setNotice("<project> is no longer on the board.")`; otherwise as today.

## Test Plan

Behaviour tests (React, over the fake factory):

1. `NewTaskDialog.test.tsx` — `it("should say the task was added and offer to start planning if planning is refused")` (replaces "should keep the task if starting its planning is refused"): alert shows the refusal, dialog says "Added to the backlog as archive-old. Planning did not start.", offers "Start planning" and "Close", no add buttons, fields read-only, task in backlog.
2. `NewTaskDialog.test.tsx` — `it("should only start planning the task added when asked again")`: after the refusal is lifted, "Start planning" closes the dialog, `archive-old` is in planning and the project has no second task.
3. `NewTaskDialog.test.tsx` — `it("should stay added if starting its planning is refused again")`: "Start planning" refused again keeps the added state and shows the refusal.
4. `NewTaskDialog.test.tsx` — `it("should close and keep the task in the backlog after planning was refused")`: "Close" closes the dialog; task in backlog.
5. `CancelDialog.test.tsx` — `it("should cancel a backlog task naming no branch")` (replaces "should cancel a task and go back to the board"): notice is exactly "Cancelled.", back on the board, task cancelled.
6. `App.notifications.test.tsx` — `it("should open the task of a notification clicked, closing any dialog")`: with the "New task" dialog open, a click about `yarrtube`/`retry-failed-downloads` closes it and shows that task's screen in `yarrtube` (regression).
7. `App.notifications.test.tsx` — `it("should stay where it is if the notification's project is no longer on the board")`: with the "New task" dialog open on `todo-cli`, a click about `gone`/`fix-dates` leaves the dialog open and says "gone is no longer on the board.".

8. `NewTaskDialog.test.tsx` — `it("should start planning the task added, not add it again, on Enter")` (audit): Enter in the short name of the added state closes the dialog with `archive-old` in planning and no second task.
9. `NewTaskDialog.test.tsx` — `it("should keep the dialog busy while planning the task added starts")` (audit): "Start planning" is disabled right after it is clicked.

Infrastructure tests: none.
