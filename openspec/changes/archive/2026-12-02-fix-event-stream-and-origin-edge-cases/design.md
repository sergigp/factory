## Review
- Task stream checks the task with the same status query as `GET …/tasks/{t}` (one refusal path for both routes), not a separate existence check in the core.
- Order: subscribe, then check, then stream, so no event published between the check and the stream is lost (the existing order subscribes first too).
- Origin guard moves from the nested `/api/v1` router to the outer router and skips paths that are not under `/api` (same `is_of_the_api` rule as the 404 fallback), not a second guard on the API fallback: that one would miss `/api/v2/…` and `//api/…`. The host guard stays outermost.
- New/changed public types and ports: none.
- HTTP API: `…/tasks/{t}/events` answers 404/400/409 instead of a silent 200 for an unknown project/task; unknown `/api` paths answer 403 instead of 404 to a foreign origin. CLI, stored files: none.
- Out of scope: `GET …/tasks/{t}/bogus` stays 405.
- Assumption: a task removed while it is followed keeps its open stream (only the start is checked).
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Test Plan
Behaviour tests, HTTP router (`crates/factory-server/src/http/tests.rs`):
1. `it_should_fail_to_follow_the_events_of_a_project_it_does_not_know`: `GET /projects/nope/tasks/add-due-dates/events` is 404 `project-not-found` with the core's message.
2. `it_should_fail_to_follow_the_events_of_a_task_it_does_not_know`: with the project named in the route, `GET …/tasks/ghost/events` is 404 `not-found` "task 'ghost' not found".
3. `it_should_fail_to_follow_the_events_of_a_task_the_directory_project_does_not_have`: same with `/projects/-/…?directory=<repo>`.
4. `it_should_fail_to_serve_a_page_of_an_origin_it_does_not_allow_a_route_the_api_does_not_have`: `GET /api/v1/bogus`, `/api/v2/version`, `//api/v1/version` with `Origin: https://elsewhere.example` are each 403 `origin-not-allowed`.
5. `it_should_tell_a_page_it_allows_that_the_api_has_no_route`: `GET /api/v1/bogus` with `Origin: tauri://localhost` is 404 `not-found` "the API has no route /api/v1/bogus".
6. `it_should_serve_the_web_ui_to_a_page_of_any_origin`: `GET /` with `Origin: https://elsewhere.example` serves the page (200).
