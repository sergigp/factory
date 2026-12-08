import { expect, it } from "vitest";
import type { PlanFile } from "../api/factory";
import { planFilesInOrder } from "./plan-files";

it("should put proposal, design and tasks first, then the rest by path", () => {
  const files = ["specs/b/spec.md", "design.md", "notes.md", "tasks.md", "specs/a/spec.md", "proposal.md"].map(file);

  expect(planFilesInOrder(files, undefined).map((ordered) => ordered.path)).toEqual([
    "proposal.md",
    "design.md",
    "tasks.md",
    "notes.md",
    "specs/a/spec.md",
    "specs/b/spec.md",
  ]);
});

it("should order files whose paths carry the plan folder", () => {
  const folder = "openspec/changes/add-due-dates";
  const files = ["specs/a/spec.md", "tasks.md", "design.md", "proposal.md"].map((name) => file(`${folder}/${name}`));

  expect(planFilesInOrder(files, folder).map((ordered) => ordered.path)).toEqual([
    `${folder}/proposal.md`,
    `${folder}/design.md`,
    `${folder}/tasks.md`,
    `${folder}/specs/a/spec.md`,
  ]);
});

function file(path: string): PlanFile {
  return { path, markdown: "" };
}
