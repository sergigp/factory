## 1. Walking skeleton

- [x] 1.1 Nothing to scaffold: design.md adds no types or signatures. Confirm the workspace builds and `scripts/run-tests.sh --rust` passes on the branch as is.

## 2. Behaviour (TDD)

- [x] 2.1 `it_should_fail_to_follow_the_events_of_a_project_it_does_not_know`: the task stream refuses an unknown named project with 404 `project-not-found` before streaming.
- [x] 2.2 `it_should_fail_to_follow_the_events_of_a_task_it_does_not_know`: the task stream refuses an unknown task of a named project with 404 `not-found`.
- [x] 2.3 `it_should_fail_to_follow_the_events_of_a_task_the_directory_project_does_not_have`: same for a project picked by `directory`.
- [ ] 2.4 `it_should_fail_to_serve_a_page_of_an_origin_it_does_not_allow_a_route_the_api_does_not_have`: a foreign origin gets 403 on `/api/v1/bogus`, `/api/v2/version` and `//api/v1/version`.
- [ ] 2.5 `it_should_tell_a_page_it_allows_that_the_api_has_no_route`: an allowed origin still gets 404 `not-found` on an unknown `/api` path.
- [ ] 2.6 `it_should_serve_the_web_ui_to_a_page_of_any_origin`: paths outside `/api` are not origin-checked.

## 3. Infrastructure adapters (TDD)

None: no adapter changes.

## 4. Verification

- [ ] 4.1 `scripts/run-tests.sh --lint --rust --web --web-ui` passes.
- [ ] 4.2 `docs/server.md`: say in the events row that `…/tasks/{t}/events` refuses an unknown project or task as `GET …/tasks/{t}` does.
- [ ] 4.3 Manual (agent): `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temp dir; curl `…/projects/nope/tasks/x/events` (404 `project-not-found`), an unknown task of an initialised project (404 `not-found`), a known task's stream (200 `text/event-stream`), `/api/v1/bogus` with `Origin: https://elsewhere.example` (403) and without it (404), `/` with the foreign origin (200); stop the server and delete the temp dir.
