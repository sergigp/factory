# Tasks

## Behaviour

- [x] `it("should disable approve once sent and say when it merges")` (`NeedsYouSection.test.tsx`): after the click, "Approved, merging soon" is disabled and the notice is shown.
- [x] `it("should let approve be clicked again after a refusal")` (`NeedsYouSection.test.tsx`): a refused approval leaves "Approve and merge" enabled.
- [x] `it("should let approve be clicked again once the task changed")` (`NeedsYouSection.test.tsx`): a task updated since its approval can be approved again.
- [x] `it("should show approved on the task screen a task approved on the board")` (`TaskAside.test.tsx`): the task screen's "Approve" shares the board's approval.
