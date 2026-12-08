import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import { refusalNotice } from "./refusal-notice";

it("should say a refusal it knows in the app's words", () => {
  const notices = [
    new Refusal("the worktree has 2 uncommitted file(s)", "work-would-be-lost"),
    new Refusal("the pull request of 'x' is not merged", "pull-request-not-merged"),
    new Refusal("task 'x' already exists", "already-exists"),
  ].map(refusalNotice);

  expect(notices).toEqual([
    { title: "The task's worktree has uncommitted work that would be lost.", detail: undefined },
    { title: "The pull request is not merged yet. Merge it on GitHub, then close the task.", detail: undefined },
    { title: "A task with that short name already exists. Pick another name.", detail: undefined },
  ]);
});

it("should say a refusal without a code in the factory's words", () => {
  expect(refusalNotice(new Refusal("cannot build a task in backlog"))).toEqual({
    title: "The factory refused",
    detail: "cannot build a task in backlog",
  });
});

it("should say any other error by its message", () => {
  expect(refusalNotice(new TypeError("Failed to fetch"))).toEqual({ title: "The factory refused", detail: "Failed to fetch" });
});

it("should say something thrown that is not an error as it is", () => {
  expect(refusalNotice("server gone")).toEqual({ title: "The factory refused", detail: "server gone" });
});
