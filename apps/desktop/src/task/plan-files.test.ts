import { expect, it } from "vitest";
import type { PlanFile } from "../api/factory";
import { planFilesInOrder } from "./plan-files";

it("should put proposal, design and tasks first, then the rest by path", () => {
  const files = ["specs/b/spec.md", "design.md", "notes.md", "tasks.md", "specs/a/spec.md", "proposal.md"].map(file);

  expect(planFilesInOrder(files, null).map((ordered) => ordered.path)).toEqual([
    "proposal.md",
    "design.md",
    "tasks.md",
    "notes.md",
    "specs/a/spec.md",
    "specs/b/spec.md",
  ]);
});

function file(path: string): PlanFile {
  return { path, markdown: "" };
}
