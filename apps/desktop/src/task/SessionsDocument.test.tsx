import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import { boardTask, onTheSampleBoard, startNewFake, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { renderInApp } from "../test-support/render-in-app";
import { useApp } from "../app/app-context";
import { useTimeline } from "../app/useBoard";
import type { Task } from "../api/factory";
import { SessionsDocument } from "./SessionsDocument";

/** A fixed moment, for what is said relative to now. */
const NOW = new Date("2026-12-04T12:00:00Z");

it("should list the timeline latest first", async () => {
  renderInApp(<Sessions task={await boardTask("config-file-support")} />);

  expect(await rows()).toEqual([
    "Stopped for you: the planner has questions.",
    "You answered: Q1.",
    "Stopped for you: the planner has questions.",
    "You started planning.",
    "Task added to the backlog.",
  ]);
});

it("should say why no agent started", async () => {
  renderInApp(<Sessions task={await boardTask("retry-failed-downloads", "yarrtube")} />, "yarrtube");

  const line = await screen.findByText(/^No agent started: /).catch(() => null);

  expect([line?.textContent, line?.className, (await rows())[0]]).toEqual([
    `No agent started: ${NOT_READY}`,
    "notice danger",
    `Could not run: ${NOT_READY}`,
  ]);
});

it("should say for how long an agent has been at work in sessions and logs", async () => {
  startNewFake(onTheSampleBoard(fakeClock(NOW)));
  const started = new Date(NOW.getTime() - 23 * 60_000).toISOString();
  renderInApp(<Sessions task={{ ...(await boardTask("export-list-as-json")), agent_started_at: started }} />);

  expect((await screen.findByText(/^An agent /).catch(() => null))?.textContent).toEqual("An agent has been at work for 23 m.");
});

it("should say an agent is at work if the factory does not send when it started", async () => {
  const fromAnOldServer = { ...(await boardTask("export-list-as-json")) };
  delete fromAnOldServer.agent_started_at;
  renderInApp(<Sessions task={fromAnOldServer} />);

  expect((await screen.findByText(/^An agent /).catch(() => null))?.textContent).toEqual("An agent is at work.");
});

it("should read the newest session without an end as running", async () => {
  renderInApp(<Sessions task={await boardTask("export-list-as-json")} />);

  expect(await rows()).toEqual([
    "Building agent: running for 14 m",
    "You approved the plan.",
    "Planning agent: no end recorded, reported nothing",
    "You started planning.",
    "Task added to the backlog.",
  ]);
});

it("should open a failed gate round to show its checks", async () => {
  const user = userEvent.setup();
  renderInApp(<Sessions task={await boardTask("shell-completions")} />);
  const round = (await screen.findAllByRole("button", { name: "Checks failed: lint" }).catch(() => []))[0];
  const closed = screen.queryByRole("table") === null;

  if (round) {
    await user.click(round);
  }

  expect([
    closed,
    screen.queryAllByRole("row").map((row) => row.textContent),
    screen.queryByLabelText("Output of lint")?.textContent?.split("\n")[0],
  ]).toEqual([true, ["buildPass", "testPass", "lintFail"], "error: unused import: `clap_complete::Shell`"]);
});

it("should show the timeline still when the scheduler cannot be read", async () => {
  theFake().refuse("scheduler", new Error("the factory server at http://lab:7777 does not answer"));
  renderInApp(<Sessions task={await boardTask("retry-failed-downloads", "yarrtube")} />, "yarrtube");

  expect([await rows(), screen.queryByText(/^No agent started: /)]).toEqual([
    [`Could not run: ${NOT_READY}`, "You started planning.", "Task added to the backlog."],
    null,
  ]);
});

it("should show yesterday's entries with their date and time", async () => {
  renderInApp(<Sessions task={await boardTask("archive-done-todos")} />);
  await rows();

  const when = screen.getByRole("list", { name: "Timeline" }).querySelector("li .when");

  expect([when?.textContent, when?.getAttribute("title")]).toEqual([
    expect.stringMatching(/^\d{1,2} [A-Z][a-z]{2}( \d{4})? \d{2}:\d{2}$/),
    expect.stringMatching(/^[A-Z][a-z]+, \d{1,2} [A-Z][a-z]+ \d{4} at \d{2}:\d{2}:\d{2}$/),
  ]);
});

it("should show a danger notice when the timeline cannot be read", async () => {
  theFake().refuse("timeline", new Refusal("task 'add-due-dates' not found"));
  renderInApp(<Sessions task={await boardTask("add-due-dates")} />);

  const notice = await screen.findByText("task 'add-due-dates' not found").catch(() => null);

  expect(notice?.className).toEqual("notice danger");
});

/** Why the fake's yarrtube cannot plan its retries. */
const NOT_READY =
  "cannot run 'retry-failed-downloads': no playbook declared for planning; set `playbook` under [planning] in the config";

/** What each row of the timeline says, once it is read. */
async function rows(): Promise<string[]> {
  const list = await screen.findByRole("list", { name: "Timeline" }).catch(() => null);
  return [...(list?.querySelectorAll("li .grow") ?? [])].map((row) => row.textContent ?? "");
}

/** The document with the timeline the task screen reads for it. */
function Sessions({ task }: { task: Task }) {
  const app = useApp();
  return <SessionsDocument task={task} timeline={useTimeline(app.project, task.slug)} />;
}
