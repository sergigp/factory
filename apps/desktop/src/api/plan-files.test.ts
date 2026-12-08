import { expect, it } from "vitest";
import { taskListProgress } from "./plan-files";

it("should count ticked and open checkboxes", () => {
  const counted = [
    "## Tasks\n\n- [x] one\n- [ ] two\n- [x] three\n- [ ] four\n- [ ] five\n",
    "- [x] a\n  * [X] b\n  - [ ] c\n[x] d\n",
  ].map(taskListProgress);

  expect(counted).toEqual([
    { done: 2, total: 5 },
    { done: 2, total: 3 },
  ]);
});

it("should have no progress without checkboxes", () => {
  expect(taskListProgress("## Tasks\n\n- write the code\n* test it\n")).toBeUndefined();
});
