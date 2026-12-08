import { afterEach, expect, it, vi } from "vitest";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { editorUrl, isOpened, openOutside, planFilePath } from "./open-outside";

afterEach(() => {
  vi.unstubAllGlobals();
});

it("should open a worktree over SSH if the server's host is set", () => {
  expect(editorUrl("/home/lab/.factory/todo cli/worktrees/add-tags", "lab")).toEqual(
    "vscode://vscode-remote/ssh-remote+lab/home/lab/.factory/todo%20cli/worktrees/add-tags",
  );
});

it("should open a worktree as a local path if no host is set", () => {
  expect(editorUrl("/Users/me/.factory/todo-cli/worktrees/add-tags", undefined)).toEqual(
    "vscode://file/Users/me/.factory/todo-cli/worktrees/add-tags",
  );
});

it("should keep the whole path if it has characters an address gives a meaning to", () => {
  expect(editorUrl("/w/my repo/issue #12/what?/100%", "me@lab")).toEqual(
    "vscode://vscode-remote/ssh-remote+me%40lab/w/my%20repo/issue%20%2312/what%3F/100%25",
  );
});

it("should keep the host apart from the path", () => {
  expect(editorUrl("/w/add-tags", "lab/../x?y#z")).toEqual("vscode://vscode-remote/ssh-remote+lab%2F..%2Fx%3Fy%23z/w/add-tags");
});

it("should open web pages and VS Code addresses", () => {
  expect(["https://github.com/o/r/pull/1", "http://lab:7777/", "vscode://file/w/add-tags"].map(isOpened)).toEqual([true, true, true]);
});

it("should ignore what is not a web page or a VS Code address", () => {
  expect(["", "javascript:alert(1)", "file:///etc/passwd", "data:text/html,x", "/w/add-tags", "github.com"].map(isOpened)).toEqual([
    false,
    false,
    false,
    false,
    false,
    false,
  ]);
});

it("should find a plan file under the plan's whole path", () => {
  expect(planFilePath("/w/add-tags", "/w/add-tags/openspec/changes/add-tags", "specs/tags/spec.md")).toEqual(
    "/w/add-tags/openspec/changes/add-tags/specs/tags/spec.md",
  );
});

it("should find a plan file in the worktree if the plan is named from it", () => {
  expect(planFilePath("/w/add-tags", "openspec/changes/add-tags", "openspec/changes/add-tags/proposal.md")).toEqual(
    "/w/add-tags/openspec/changes/add-tags/proposal.md",
  );
});

it("should hand a link to the system in the desktop app", async () => {
  const window = fakeDesktopWindow();

  await openOutside("https://github.com/o/r/pull/1");

  expect(window.opened).toEqual(["https://github.com/o/r/pull/1"]);
});

it("should open a web page in a new tab in a browser", async () => {
  const tabs = fakeBrowserTabs();

  await openOutside("https://github.com/o/r/pull/1");

  expect(tabs.opened).toEqual([["https://github.com/o/r/pull/1", "_blank", "noopener"]]);
});

it("should ignore a link it does not open", async () => {
  const window = fakeDesktopWindow();
  const tabs = fakeBrowserTabs();

  await openOutside("javascript:alert(1)");
  await openOutside("");

  expect([window.opened, tabs.opened]).toEqual([[], []]);
});

/** The browser's `window.open`, as the tabs it was asked to open. */
function fakeBrowserTabs(): { opened: unknown[][] } {
  const tabs = { opened: [] as unknown[][] };
  vi.stubGlobal("open", (...args: unknown[]) => {
    tabs.opened.push(args);
    return null;
  });
  return tabs;
}
