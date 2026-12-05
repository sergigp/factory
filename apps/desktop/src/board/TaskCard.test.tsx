import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, onTestFinished, vi } from "vitest";
import { Refusal } from "../api/factory";
import { READY, WITHOUT_PLAYBOOKS, boardTask, theFake } from "../test-support/fake-board";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { renderInApp } from "../test-support/render-in-app";
import { TaskCard } from "./TaskCard";

/** A fixed moment, for what is said relative to now. */
const NOW = new Date("2026-12-04T12:00:00Z");

it("should open the task when its title is clicked", async () => {
  const { asked } = renderInApp(<TaskCard task={await boardTask("export-list-as-json")} readiness={READY} />);

  await userEvent.click(screen.getByRole("button", { name: "A --json flag on the list command, for scripts." }));

  expect(asked.routes).toEqual([{ name: "task", slug: "export-list-as-json" }]);
});

it("should show the task's title in place of its description", async () => {
  renderInApp(<TaskCard task={{ ...(await boardTask("archive-done-todos")), title: "Archive done todos" }} readiness={READY} />);

  expect(buttonNames()).toEqual(["Archive done todos", "Start planning"]);
});

it("should head a card without trailing punctuation, the description as tooltip", async () => {
  const description = "Add a --due flag to the add command, and:";
  renderInApp(<TaskCard task={{ ...(await boardTask("archive-done-todos")), title: null, description }} readiness={READY} />);

  const title = screen.getAllByRole("button")[0];
  expect([title.textContent, title.title]).toEqual(["Add a --due flag to the add command, and", description]);
});

it("should offer to start planning a backlog task", async () => {
  renderInApp(<TaskCard task={await boardTask("archive-done-todos")} readiness={READY} />);

  expect(buttonNames()).toEqual(["Move finished todos out of the main list into an archive file.", "Start planning"]);
  expect(screen.getByText(/^Added /)).toBeInTheDocument();
});

it("should start planning a backlog task", async () => {
  const { asked } = renderInApp(<TaskCard task={await boardTask("archive-done-todos")} readiness={READY} />);

  await userEvent.click(screen.getByRole("button", { name: "Start planning" }));

  await waitFor(async () => expect((await boardTask("archive-done-todos")).phase).toEqual("planning"));
  expect(asked.refusals).toEqual([]);
});

it("should disable Start planning in a project that is not ready", async () => {
  const { asked } = renderInApp(<TaskCard task={await boardTask("archive-done-todos")} readiness={WITHOUT_PLAYBOOKS} />);
  const start = screen.getByRole("button", { name: "Start planning" });

  await userEvent.click(start);

  expect([start.hasAttribute("disabled"), start.title, (await boardTask("archive-done-todos")).phase, asked.refusals]).toEqual([
    true,
    "The project is not ready",
    "backlog",
    [],
  ]);
});

it("should fail to start planning if the factory refuses", async () => {
  theFake().refuse("plan", new Refusal("project 'todo-cli' is paused"));
  const { asked } = renderInApp(<TaskCard task={await boardTask("archive-done-todos")} readiness={READY} />);

  await userEvent.click(screen.getByRole("button", { name: "Start planning" }));

  await waitFor(() => expect(asked.refusals).toEqual([{ title: "The factory refused", detail: "project 'todo-cli' is paused" }]));
  expect((await boardTask("archive-done-todos")).phase).toEqual("backlog");
});

it("should offer nothing but the task while an agent works on it", async () => {
  renderInApp(<TaskCard task={await boardTask("export-list-as-json")} readiness={READY} />);

  expect(buttonNames()).toEqual(["A --json flag on the list command, for scripts."]);
  expect(screen.getByText("Agent is building")).toBeInTheDocument();
});

it("should show for how long the task has been in its phase on a card", async () => {
  vi.useFakeTimers({ now: NOW, toFake: ["Date"] });
  onTestFinished(() => {
    vi.useRealTimers();
  });
  const since = new Date(NOW.getTime() - 55 * 60_000).toISOString();
  renderInApp(<TaskCard task={{ ...(await boardTask("export-list-as-json")), phase_clock: { seconds: 600, since } }} readiness={READY} />);

  expect(buttonNames()).toEqual(["A --json flag on the list command, for scripts."]);
  expect(screen.getByText("Agent is building · 1 h 05 min")).toBeInTheDocument();
});

it("should show only the status line's time on a card", async () => {
  vi.useFakeTimers({ now: NOW, toFake: ["Date"] });
  onTestFinished(() => {
    vi.useRealTimers();
  });
  const since = new Date(NOW.getTime() - 55 * 60_000).toISOString();
  const updated = new Date(NOW.getTime() - 3 * 60_000).toISOString();
  renderInApp(<TaskCard task={{ ...(await boardTask("export-list-as-json")), phase_clock: { seconds: 600, since }, updated_at: updated, plan_progress: null }} readiness={READY} />);

  expect(Array.from(screen.getByRole("article").querySelectorAll("p")).map((line) => line.textContent)).toEqual(["Agent is building · 1 h 05 min"]);
});

it("should show a running agent without a time if the factory does not send its phase time", async () => {
  const fromAnOldServer = { ...(await boardTask("export-list-as-json")) };
  delete fromAnOldServer.phase_clock;
  delete fromAnOldServer.agent_started_at;
  renderInApp(<TaskCard task={fromAnOldServer} readiness={READY} />);

  expect([screen.getByText("Agent is building").textContent, screen.queryByText(/NaN/)]).toEqual(["Agent is building", null]);
});

it("should show the build progress of a building task", async () => {
  renderInApp(<TaskCard task={{ ...(await boardTask("export-list-as-json")), plan_progress: { done: 2, total: 5 } }} readiness={READY} />);

  const bar = screen.queryByRole("progressbar", { name: "Build progress" });
  expect([screen.queryByText("2 of 5 tasks done") !== null, bar?.getAttribute("value"), bar?.getAttribute("max")]).toEqual([true, "2", "5"]);
});

it("should show no build progress if none is known", async () => {
  renderInApp(<TaskCard task={{ ...(await boardTask("export-list-as-json")), plan_progress: null }} readiness={READY} />);

  expect([screen.queryByText(/tasks done/), screen.queryByRole("progressbar")]).toEqual([null, null]);
});

it("should say what a blocked task waits on you for", async () => {
  renderInApp(<TaskCard task={await boardTask("priority-levels")} readiness={READY} />);

  expect(buttonNames()).toEqual(["Give each todo a priority and sort by it."]);
  expect(screen.getByText("Waiting on you: 2 findings to decide")).toBeInTheDocument();
});

it("should show the stopped phase time of a task that waits on you", async () => {
  renderInApp(<TaskCard task={{ ...(await boardTask("priority-levels")), phase_clock: { seconds: 2400, since: null } }} readiness={READY} />);

  expect(screen.getByText("Waiting on you: 2 findings to decide · 40 min")).toBeInTheDocument();
});

it("should offer the pull request and closing a published task", async () => {
  renderInApp(<TaskCard task={await boardTask("sort-by-created-date")} readiness={READY} />);

  expect(buttonNames()).toEqual(["A --sort created option on the list command.", "Open pull request", "Close if merged"]);
  expect(screen.getByText("Pull request is open. Review and merge it on GitHub.")).toBeInTheDocument();
});

it("should open the pull request outside the app", async () => {
  const window = fakeDesktopWindow();
  renderInApp(<TaskCard task={await boardTask("sort-by-created-date")} readiness={READY} />);

  await userEvent.click(screen.getByRole("button", { name: "Open pull request" }));

  await waitFor(() => expect(window.opened).toEqual(["https://github.com/sample/todo-cli/pull/14"]));
});

it("should close a task whose pull request is merged", async () => {
  const { asked } = renderInApp(<TaskCard task={await boardTask("cache-channel-thumbnails", "yarrtube")} readiness={READY} />, "yarrtube");

  await userEvent.click(screen.getByRole("button", { name: "Close if merged" }));

  expect(screen.getByRole("button", { name: "Checking the pull request…" })).toBeDisabled();
  await waitFor(() => expect(asked.notices).toEqual(["Pull request merged. Task closed."]));
  expect((await boardTask("cache-channel-thumbnails", "yarrtube")).phase).toEqual("closed");
  expect(screen.getByRole("button", { name: "Close if merged" })).toBeEnabled();
});

it("should say not yet if the pull request is not merged", async () => {
  const { asked } = renderInApp(<TaskCard task={await boardTask("sort-by-created-date")} readiness={READY} />);

  await userEvent.click(screen.getByRole("button", { name: "Close if merged" }));

  await waitFor(() => expect(asked.notices).toEqual(["Not merged yet. Merge the pull request on GitHub, then close the task."]));
  expect([asked.refusals, (await boardTask("sort-by-created-date")).phase]).toEqual([[], "published"]);
});

it("should fail to close if the factory refuses for another reason", async () => {
  theFake().refuse("close", new Refusal("gh is not logged in"));
  const { asked } = renderInApp(<TaskCard task={await boardTask("sort-by-created-date")} readiness={READY} />);

  await userEvent.click(screen.getByRole("button", { name: "Close if merged" }));

  await waitFor(() => expect(asked.refusals).toEqual([{ title: "The factory refused", detail: "gh is not logged in" }]));
  expect(asked.notices).toEqual([]);
});

it("should show a closed task quietly, with when it closed", async () => {
  renderInApp(<TaskCard task={await boardTask("add-done-command")} readiness={READY} />);

  expect(buttonNames()).toEqual(["Add a done command."]);
  expect(screen.getByText(/^Closed \d+ \w+$/)).toBeInTheDocument();
});

it("should show a cancelled card quietly with the day it was cancelled", async () => {
  renderInApp(<TaskCard task={{ ...(await boardTask("remote-sync")), updated_at: "2026-11-28T12:00:00Z" }} readiness={READY} />);

  const card = screen.getByRole("article");
  expect([card.classList.contains("card-quiet"), buttonNames(), Array.from(card.querySelectorAll("p")).map((line) => line.textContent)]).toEqual([
    true,
    ["Sync todos with a remote server."],
    ["Cancelled 28 Nov"],
  ]);
});

it("should tag a cancelled card", async () => {
  renderInApp(<TaskCard task={{ ...(await boardTask("remote-sync")), updated_at: "2026-11-28T12:00:00Z" }} readiness={READY} />);

  const title = screen.getByRole("button", { name: "Sync todos with a remote server." });
  const card = screen.getByRole("article");
  expect([title.parentElement?.textContent, card.classList.contains("card-cancelled"), screen.getByText("Cancelled 28 Nov").tagName]).toEqual([
    "Sync todos with a remote server.Cancelled",
    true,
    "P",
  ]);
});

it("should show a skeleton while the title is being made", async () => {
  const task = { ...(await boardTask("archive-done-todos")), title: null, title_pending: true };
  renderInApp(<TaskCard task={task} readiness={READY} />);

  const card = screen.getByRole("article");
  expect([card.getAttribute("aria-busy"), card.textContent, screen.queryAllByRole("button")]).toEqual(["true", "Naming the task…", []]);
});

it("should show the description if the title is not being made", async () => {
  const { title_pending: _absent, ...older } = { ...(await boardTask("archive-done-todos")), title: null };
  const description = "Move finished todos out of the main list into an archive file.";

  const cards = [false, undefined].map((pending) => {
    const task = pending === undefined ? older : { ...older, title_pending: pending };
    const { unmount } = renderInApp(<TaskCard task={task} readiness={READY} />);
    const names = buttonNames();
    unmount();
    return names;
  });

  expect(cards).toEqual([
    [description, "Start planning"],
    [description, "Start planning"],
  ]);
});

function buttonNames(): string[] {
  return screen.getAllByRole("button").map((button) => button.textContent ?? "");
}
