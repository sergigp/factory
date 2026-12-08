import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { Refusal, type AgentSession, type HistoryEntry, type Phase } from "../api/factory";
import type { FakeTask } from "../api/fake-task";
import { boardTask, startNewFake, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { renderInApp } from "../test-support/render-in-app";
import { useApp } from "../app/app-context";
import { useTimeline } from "../app/use-timeline";
import type { Task } from "../api/factory";
import { SessionsDocument } from "./SessionsDocument";

/** A fixed moment, for what is said relative to now. */
const NOW = new Date("2026-12-04T12:00:00Z");

it("should list the timeline latest first", async () => {
  onABoardWith(
    aFakeTask(
      { slug: "config-file-support", phase: "planning", blocked: "the planner has questions" },
      {
        history: [
          entry(days(1), "created", "backlog", "backlog"),
          entry(ago(40), "started", "backlog", "planning"),
          entry(ago(30), "needs-human", "planning", "planning", "the planner has questions"),
          entry(ago(18), "answered", "planning", "planning", "Q1"),
          entry(ago(12), "needs-human", "planning", "planning", "the planner has questions"),
        ],
      },
    ),
  );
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
  onYarrtubeWith(aTaskThatCouldNotRun());
  renderInApp(<Sessions task={await boardTask("retry-failed-downloads", "yarrtube")} />, "yarrtube");

  const line = await screen.findByText(/^No agent started: /).catch(() => null);

  expect([line?.textContent, line?.className, (await rows())[0]]).toEqual([
    `No agent started: ${NOT_READY}`,
    "notice danger",
    `Could not run: ${NOT_READY}`,
  ]);
});

it("should say for how long an agent has been at work in sessions and logs", async () => {
  onABoardWith(aTaskBeingBuilt());
  const started = new Date(NOW.getTime() - 23 * 60_000).toISOString();
  renderInApp(<Sessions task={{ ...(await boardTask("export-list-as-json")), agent_started_at: started }} />);

  expect((await screen.findByText(/^An agent /).catch(() => null))?.textContent).toEqual("An agent has been at work for 23 m.");
});

it("should say an agent is at work if the factory does not send when it started", async () => {
  onABoardWith(aTaskBeingBuilt());
  const fromAnOldServer = { ...(await boardTask("export-list-as-json")) };
  delete fromAnOldServer.agent_started_at;
  renderInApp(<Sessions task={fromAnOldServer} />);

  expect((await screen.findByText(/^An agent /).catch(() => null))?.textContent).toEqual("An agent is at work.");
});

it("should read the newest session without an end as running", async () => {
  onABoardWith(aTaskBeingBuilt());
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
  onABoardWith(
    aFakeTask(
      { slug: "shell-completions", phase: "building", blocked: "round cap reached in building; gate failed: lint", failed_checks: "lint" },
      { history: [entry(ago(4), "gate failed", "building", "building", "lint")] },
    ),
  );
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
  onYarrtubeWith(aTaskThatCouldNotRun());
  theFake().refuse("scheduler", new Error("the factory server at http://lab:7777 does not answer"));
  renderInApp(<Sessions task={await boardTask("retry-failed-downloads", "yarrtube")} />, "yarrtube");

  expect([await rows(), screen.queryByText(/^No agent started: /)]).toEqual([
    [`Could not run: ${NOT_READY}`, "You started planning.", "Task added to the backlog."],
    null,
  ]);
});

it("should show yesterday's entries with their date and time", async () => {
  onABoardWith(aFakeTask({ slug: "archive-done-todos" }, { history: [entry(days(1), "created", "backlog", "backlog")] }));
  renderInApp(<Sessions task={await boardTask("archive-done-todos")} />);
  await rows();

  const when = screen.getByRole("list", { name: "Timeline" }).querySelector("li .when");

  expect([when?.textContent, when?.getAttribute("title")]).toEqual([
    expect.stringMatching(/^\d{1,2} [A-Z][a-z]{2}( \d{4})? \d{2}:\d{2}$/),
    expect.stringMatching(/^[A-Z][a-z]+, \d{1,2} [A-Z][a-z]+ \d{4} at \d{2}:\d{2}:\d{2}$/),
  ]);
});

it("should show a danger notice when the timeline cannot be read", async () => {
  onABoardWith(aFakeTask({ slug: "add-due-dates", phase: "ready-to-build" }));
  theFake().refuse("timeline", new Refusal("task 'add-due-dates' not found"));
  renderInApp(<Sessions task={await boardTask("add-due-dates")} />);

  const notice = await screen.findByText("task 'add-due-dates' not found").catch(() => null);

  expect(notice?.className).toEqual("notice danger");
});

/** Why yarrtube cannot plan its retries. */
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

function onABoardWith(task: FakeTask): void {
  startNewFake({ projects: [aFakeProject([task])], clock: fakeClock(NOW) });
}

function onYarrtubeWith(task: FakeTask): void {
  startNewFake({ projects: [aFakeProject([task], { name: "yarrtube", repository: "~/dev/personal/yarrtube" })], clock: fakeClock(NOW) });
}

/** A task in planning whose agent the factory could not run. */
function aTaskThatCouldNotRun(): FakeTask {
  return aFakeTask(
    { slug: "retry-failed-downloads", phase: "planning", updated_at: ago(3) },
    {
      history: [entry(ago(5), "created", "backlog", "backlog"), entry(ago(3), "started", "backlog", "planning")],
      run_failures: [{ at: ago(2), phase: "planning", message: NOT_READY }],
    },
  );
}

/** A task whose building agent started 14 minutes ago, after a planning session with no end recorded. */
function aTaskBeingBuilt(): FakeTask {
  return aFakeTask(
    { slug: "export-list-as-json", phase: "building", agent_running: true, updated_at: ago(14) },
    {
      asked: true,
      history: [entry(days(1), "created", "backlog", "backlog"), entry(ago(90), "started", "backlog", "planning"), entry(ago(15), "approved", "ready-to-build", "building")],
      sessions: [unended(ago(88), "planning"), unended(ago(14), "building")],
    },
  );
}

/** A session with nothing recorded of its end. */
function unended(at: string, phase: Phase): AgentSession {
  return { at, phase, log: `logs/${phase}.jsonl`, ended: undefined, seconds: undefined, outcome: undefined, usage: undefined };
}

function entry(at: string, event: string, from: Phase, to: Phase, note?: string): HistoryEntry {
  return { at, event, from, to, note };
}

function ago(minutes: number): string {
  return new Date(NOW.getTime() - minutes * 60_000).toISOString();
}

function days(count: number): string {
  return ago(count * 24 * 60);
}
