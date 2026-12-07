import { expect, it } from "vitest";
import { taskChecklist } from "./task-checklist";

it("should group checkbox lines under their headings", () => {
  expect(taskChecklist("## Walking skeleton\n\n- [x] one\n\n## Empty\n\ntext\n## Behaviour\n- [x] two\n- [ ] three\n")).toEqual([
    { heading: "Walking skeleton", items: [{ text: "one", done: true }] },
    {
      heading: "Behaviour",
      items: [
        { text: "two", done: true },
        { text: "three", done: false },
      ],
    },
  ]);
});

it("should keep items before any heading", () => {
  expect(taskChecklist("- [ ] early")).toEqual([{ heading: undefined, items: [{ text: "early", done: false }] }]);
});
