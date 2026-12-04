# Design

## Review

- Nothing waits here and nothing waits elsewhere: `WaitingStrip` renders nothing, not an empty "Waiting on you · 0" band.
- Nothing waits here but other projects wait: the strip keeps only the "<n> waiting in <project>" pills (still styled `strip-empty`), not hidden whole, so other projects' waiting tasks stay one click away.
- The "Waiting on you · <n>" heading and the cards render only when the current project has a waiting task; "Nothing here needs you." is removed.
- New or changed public types and ports: none (`WaitingStrip` keeps its props; it may now return `null`).
- HTTP API, CLI or stored-file format changes: none.
- Out of scope: the task screen's "Waiting on you" label and "<i> of <n> waiting on you", the project menu's counts, notifications.
- Assumption (decided without asking): showing the pills alone when only other projects wait, since the brief only names the "0" heading.
- Risk: the e2e happy path asserted "Nothing here needs you."; it now asserts the strip is hidden.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Test Plan

1. Through the entry point (component tests, `apps/desktop/src/board/WaitingStrip.test.tsx`)
   1. `it("should show no strip if nothing waits anywhere")`: with `tasks=[export-list-as-json]` (not waiting) and `elsewhere=[]`, no region named "Waiting on you" is in the document. Replaces `it("should say nothing needs you if nothing waits")`.
   2. `it("should show only the other projects if nothing waits here")`: with `tasks=[export-list-as-json]` and `elsewhere=[yarrtube]`, the region "Waiting on you" holds the button "1 waiting in yarrtube", and neither a heading "Waiting on you · 0" nor the text "Nothing here needs you." is in the document.
4. End to end (`e2e-tests/tests/happy-path.spec.js`)
   1. `a task goes from the board to a published pull request and is closed`: once the task is published, the step that asserted "Nothing here needs you." asserts instead that the "Waiting on you" region is hidden.
