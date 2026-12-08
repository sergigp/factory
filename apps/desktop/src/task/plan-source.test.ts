import { expect, it } from "vitest";
import { aTask } from "../test-support/task-builder";
import { planFileUrl, planSourceLine } from "./plan-source";

const FOLDER = "openspec/changes/archive/2026-12-07-board-polish";

it("should say the folder and the branch", () => {
  expect(planSourceLine({ folder: FOLDER, branch: "main" })).toBe(`Read from ${FOLDER}/ on main.`);
});

it("should say the folder in the worktree", () => {
  expect(planSourceLine({ folder: FOLDER })).toBe(`Read from ${FOLDER}/ in the worktree.`);
});

it("should build the github file url from the pull request", () => {
  const task = aTask({ pull_request_url: "https://github.com/acme/todo/pull/31" });

  expect(planFileUrl(task, { folder: FOLDER, branch: "main" }, "proposal.md")).toBe(`https://github.com/acme/todo/blob/main/${FOLDER}/proposal.md`);
});

it("should give no url without a pull request", () => {
  const withPullRequest = aTask({ pull_request_url: "https://github.com/acme/todo/pull/31" });

  expect([planFileUrl(aTask(), { folder: FOLDER, branch: "main" }, "proposal.md"), planFileUrl(withPullRequest, { folder: FOLDER }, "proposal.md")]).toEqual([undefined, undefined]);
});
