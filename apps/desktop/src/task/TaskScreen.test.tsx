import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, onTestFinished, vi } from "vitest";
import { Refusal, type AgentSession, type Comment, type ProjectBoard } from "../api/factory";
import { READY, boardProject, boardTask, theFake } from "../test-support/fake-board";
import { openTask, renderApp } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { TaskScreen } from "./TaskScreen";

const CONFIG = "Read defaults from a config file in the home directory.";
const DUE_DATES = "Set a due date on a todo and see what is overdue.";
const JSON_FLAG = "A --json flag on the list command, for scripts.";
const COMPLETIONS = "Generate shell completions for bash, zsh and fish.";
const IMPORT = "Import todos from a CSV file.";
const PRIORITY = "Give each todo a priority and sort by it.";
const ARCHIVE = "Move finished todos out of the main list into an archive file.";

it("should show the task and where it stands", async () => {
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  expect(screen.getByTitle(DUE_DATES)).toBeInTheDocument();
  expect(screen.getByText("2 of 7 waiting on you")).toBeInTheDocument();
  expect(screen.queryByRole("list", { name: "Phases" })).not.toBeInTheDocument();
});

it("should not say where the task stands in the top bar", async () => {
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  const waiting = screen.getByRole("banner").textContent;
  await user.click(screen.getByRole("button", { name: "Board" }));
  await openTask(user, JSON_FLAG);
  const building = screen.getByRole("banner").textContent;

  expect([waiting, building].map((text) => /Agent is building|Waiting on you|Waiting for an agent/.test(text ?? ""))).toEqual([false, false]);
});

it("should head the task with its title and keep the description as tooltip", async () => {
  theFake().setTitle("todo-cli", "add-due-dates", "Due dates and overdue filter");
  const user = await renderApp();

  await openTask(user, "Due dates and overdue filter");

  expect([screen.getByTitle(DUE_DATES).textContent, screen.getByText(DUE_DATES, { selector: "p" })]).toEqual([expect.stringMatching(/^#\d+ Due dates and overdue filter$/), expect.anything()]);
});

it("should walk through what waits on you", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);
  const steps = [screen.getByText(/waiting on you$/).textContent];
  const next = async () => {
    await user.click(screen.getByRole("button", { name: "Next waiting" }));
    await screen.findByRole("heading", { name: "Activity" });
    steps.push(screen.getByText(/waiting on you$/).textContent);
  };

  await next();
  await next();
  await next();
  await next();
  await next();
  await next();
  await next();

  expect(steps).toEqual(["1 of 7 waiting on you", "2 of 7 waiting on you", "3 of 7 waiting on you", "4 of 7 waiting on you", "5 of 7 waiting on you", "6 of 7 waiting on you", "7 of 7 waiting on you", "1 of 7 waiting on you"]);
  expect(screen.getByTitle(CONFIG)).toBeInTheDocument();
});

it("should go to the first task waiting from one that does not wait", async () => {
  const user = await renderApp();
  await openTask(user, JSON_FLAG);

  expect(screen.queryByText(/waiting on you$/)).not.toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Next waiting" }));

  expect(await screen.findByTitle(CONFIG)).toBeInTheDocument();
});

it("should hide Next waiting if no other task waits", async () => {
  const onlyThis = { ...emptyProject(), tasks: [await boardTask("add-due-dates")] };
  const only = renderInApp(<TaskScreen slug="add-due-dates" project={onlyThis} />);
  await screen.findByRole("heading", { name: "Activity" });
  const shown = [screen.getByRole("banner").textContent?.includes("1 of 1 waiting on you"), screen.queryByRole("button", { name: /^Next/ })];
  only.unmount();

  renderInApp(<TaskScreen slug="add-due-dates" project={emptyProject()} />);
  await screen.findByRole("heading", { name: "Activity" });

  expect([...shown, screen.queryByRole("button", { name: /^Next/ })]).toEqual([true, null, null]);
});

it("should open on the overview with the questions of a task waiting on you", async () => {
  const user = await renderApp();

  await openTask(user, CONFIG);

  expect([tabLabels(), selectedTab(), within(panel("Overview")).getByRole("heading", { level: 1 }).textContent]).toEqual([
    ["Overview", "Plan", "Questions · 3 open", "Activity", "Logs"],
    "Overview",
    "The agent has 3 questions",
  ]);
});

it("should open on the plan of a task waiting for approval", async () => {
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  expect([
    tabLabels(),
    selectedTab(),
    within(panel("Plan")).getAllByRole("tab").map((tab) => tab.textContent),
    within(aside()).getByRole("heading", { name: "Your verdict" }) !== null,
  ]).toEqual([["Overview", "Plan", "Questions · 1", "Activity", "Logs"], "Plan", ["proposal.md", "design.md", "tasks.md · 0/7", "specs/todo-add/spec.md"], true]);
});

it("should show only the tabs a task has", async () => {
  const user = await renderApp();

  await openTask(user, ARCHIVE);

  expect([tabLabels(), selectedTab()]).toEqual([["Overview", "Activity", "Logs"], "Overview"]);
});

it("should show where a task stands while an agent works on it", async () => {
  await theFake().build("todo-cli", "add-due-dates");
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  const overview = panel("Overview");
  expect([
    overview.querySelector("p")?.textContent,
    activityTexts(overview).slice(0, 2),
    within(overview).queryByRole("tablist", { name: "Plan files" }),
    within(overview).queryByText("Which date formats should --due accept?"),
    within(aside()).getByRole("heading", { level: 2, name: "Agent is building" }).closest("section")?.textContent,
  ]).toEqual([expect.stringMatching(/^Agent is building/), ["Building agent · running for <1 m", "You approved the plan."], null, null, "Agent is buildingThis page updates when the agent is done."]);
});

it("should not head the overview with the status line", async () => {
  await theFake().build("todo-cli", "add-due-dates");
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  expect(screen.queryAllByRole("heading", { level: 1 }).map((heading) => heading.textContent)).toEqual([]);
});

it("should show where a task stands once closed", async () => {
  const user = await renderApp();

  await openTask(user, "Pin a todo to the top of the list.");

  const overview = panel("Overview");
  expect([overview.querySelector("p")?.textContent, activityTexts(overview)[0]]).toEqual([expect.stringMatching(/^Closed/), "You closed the task."]);
});

it("should show the findings of a task verified", async () => {
  await theFake().answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "leave" }, comment: "" });
  const user = await renderApp();

  await openTask(user, PRIORITY);

  const findings = within(panel("Overview")).getByRole("heading", { name: "Findings of verification · 5" }).closest("section");
  expect(within(findings!).getAllByRole("row").map((row) => row.lastElementChild?.textContent)).toEqual(["Status", "Fixed", "To fix", "Fixed", "Left", "Left"]);
});

it("should list the comments of the pull request with their outcomes", async () => {
  theFake().setComments("todo-cli", "sort-by-created-date", REVIEW_COMMENTS);
  const user = await renderApp();

  await openTask(user, "A --sort created option on the list command.");

  const comments = (await screen.findByRole("heading", { name: "Comments on the pull request · 3" })).closest("section")!;
  expect(within(comments).getAllByRole("listitem").map((comment) => Array.from(comment.children).map((line) => line.textContent))).toEqual([
    ["alice · src/todo.rs:42", "Call it created_at.", "Done: renamed"],
    ["coderabbit bot", "Export as CSV too?", "Follow-up export-todos-csv: split later"],
    ["bob", "Looks good, one nit.", "Waiting for the agent"],
  ]);
});

it("should open the follow-up task of a comment", async () => {
  theFake().setComments("todo-cli", "sort-by-created-date", REVIEW_COMMENTS);
  const { asked } = renderInApp(<TaskScreen slug="sort-by-created-date" project={await boardProject("todo-cli")} />);

  await userEvent.click(await screen.findByRole("button", { name: "Follow-up export-todos-csv: split later" }));

  expect(asked.routes).toEqual([{ name: "task", slug: "export-todos-csv" }]);
});

it("should show the plan of a task at work in its tab", async () => {
  const user = await renderApp();
  await openTask(user, JSON_FLAG);

  await user.click(screen.getByRole("tab", { name: "Plan" }));

  expect([
    within(panel("Plan"))
      .getAllByRole("tab")
      .map((tab) => [tab.textContent, tab.getAttribute("aria-selected")]),
    screen.queryByRole("region", { name: "Change" }),
  ]).toEqual([
    [
      ["proposal.md", "true"],
      ["design.md", "false"],
      ["tasks.md · 2/5", "false"],
      ["specs/export-list-as-json/spec.md", "false"],
    ],
    null,
  ]);
});

it("should keep the plan file chosen when the task's need changes", async () => {
  const user = await renderApp();
  await openTask(user, PRIORITY);
  await user.click(screen.getByRole("tab", { name: "Plan" }));
  await user.click(within(panel("Plan")).getByRole("tab", { name: "tasks.md · 3/4" }));

  await theFake().answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "plan" }, comment: "" });
  await screen.findByRole("heading", { level: 1, name: "Sent back from Verification: the plan must change" });
  const after = selectedTab();
  await user.click(screen.getByRole("tab", { name: "Plan" }));

  expect([after, within(panel("Plan")).getByRole("tab", { selected: true }).textContent]).toEqual(["Overview", "tasks.md · 3/4"]);
});

it("should list every question with its answer", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(screen.getByRole("tab", { name: "Questions · 3 open" }));

  expect(within(panel("Questions")).getAllByRole("listitem").map((row) => row.textContent)).toEqual([
    "Q1Where should the file live?In ~/.config/todo/, following XDG.",
    "Q2Which format should the config file use?Not answered yet",
    "Q3What wins when a flag and the config file disagree?Not answered yet",
    "Q4Which settings should the first version support?Not answered yet",
  ]);
});

it("should list the activity of a task by day", async () => {
  vi.useFakeTimers({ now: new Date(2026, 11, 4, 12, 0), toFake: ["Date"] });
  onTestFinished(() => {
    vi.useRealTimers();
  });
  theFake().reset();
  await theFake().build("todo-cli", "add-due-dates");
  const user = await renderApp();
  await openTask(user, DUE_DATES);

  await user.click(screen.getByRole("tab", { name: "Activity" }));

  expect(days(panel("Activity"))).toEqual([
    [
      "Today",
      [
        ["12:00", "Agent", "Building agent · running for <1 m"],
        ["12:00", "You", "You approved the plan."],
        ["11:35", "Factory", "Moved to Ready to build: checks passed."],
        ["11:11", "You", "You answered: Q1."],
        ["11:08", "Factory", "Stopped for you: the planner has questions."],
        ["11:00", "You", "You started planning."],
      ],
    ],
    ["2 Dec", [["12:00", "You", "Task added to the backlog."]]],
  ]);
});

it("should show failed attempts in a row as one group", async () => {
  const user = await renderApp();
  await openTask(user, IMPORT);

  await user.click(screen.getByRole("tab", { name: "Activity" }));

  const activity = panel("Activity");
  const group = activityRows(activity).find((row) => row.textContent?.includes("failed attempts"));
  expect([
    group?.querySelector(".activity-text")?.textContent,
    group?.classList.contains("tone-danger"),
    within(group!).getByRole("button", { name: "Show attempts" }).getAttribute("aria-expanded"),
    activity.textContent?.includes("/home/"),
  ]).toEqual([expect.stringMatching(/^3 failed attempts in Building · \d\d:\d\d to \d\d:\d\d · exited with status 1$/), true, "false", false]);
});

it("should expand a group of failed attempts", async () => {
  const user = await renderApp();
  await openTask(user, IMPORT);
  await user.click(screen.getByRole("tab", { name: "Activity" }));

  await user.click(within(panel("Activity")).getByRole("button", { name: "Show attempts" }));

  const attempts = within(panel("Activity")).getByRole("list", { name: "Attempts" });
  expect(within(attempts).getAllByRole("listitem").map((row) => row.querySelector(".activity-text")?.textContent)).toEqual([
    "Building agent · 1m 0s · exited with status 1",
    "Building agent · 1m 0s · exited with status 1",
    "Building agent · 1m 0s · exited with status 1",
  ]);
});

it("should say the reason of a plan gap once in the activity", async () => {
  await sendBackForAPlanGap();
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await user.click(screen.getByRole("tab", { name: "Activity" }));

  const activity = panel("Activity");
  expect([activityTexts(activity).slice(0, 3), activity.textContent?.split(REASON).length]).toEqual([
    [`Back to Planning for a gap in the plan: ${REASON}.`, "Verification agent · 0m 6s · reported a gap in the plan", "You answered: F2=fix, F4=plan."],
    2,
  ]);
});

it("should cut a long note in the activity behind more", async () => {
  const feedback = "Accept relative dates. ".repeat(14).slice(0, 300);
  await theFake().feedback("todo-cli", "add-due-dates", feedback);
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  await user.click(screen.getByRole("tab", { name: "Activity" }));
  const feedbackRow = () => activityRows(panel("Activity")).find((row) => row.textContent?.includes("You sent the plan back"));
  const seen = [feedbackRow()?.querySelector(".grow")?.textContent];

  await user.click(within(feedbackRow()!).getByRole("button", { name: "more" }));
  seen.push(feedbackRow()?.querySelector(".grow")?.textContent);
  await user.click(within(feedbackRow()!).getByRole("button", { name: "less" }));
  seen.push(feedbackRow()?.querySelector(".grow")?.textContent);

  expect(seen).toEqual([`You sent the plan back: ${feedback.slice(0, 140)}….more`, `You sent the plan back: ${feedback}.less`, `You sent the plan back: ${feedback.slice(0, 140)}….more`]);
});

it("should open a session log in the logs tab", async () => {
  await theFake().build("todo-cli", "add-due-dates");
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  await user.click(screen.getByRole("tab", { name: "Activity" }));
  const session = activityRows(panel("Activity")).find((row) => row.textContent?.includes("Building agent"));

  await user.click(within(session!).getByRole("button", { name: "Open log" }));

  const log = newestLog((await theFake().task("todo-cli", "add-due-dates")).sessions);
  const dialog = screen.getByRole("dialog", { name: "Agent session" });
  expect([selectedTab(), within(dialog).queryByText(log) !== null]).toEqual(["Logs", true]);
});

it("should open the log a note names", async () => {
  const user = await renderApp();
  await openTask(user, IMPORT);
  await user.click(screen.getByRole("tab", { name: "Activity" }));
  const stopped = activityRows(panel("Activity")).find((row) => row.textContent?.includes("Stopped for you"));
  const sentence = stopped?.querySelector(".activity-text")?.textContent;

  await user.click(within(stopped!).getByRole("button", { name: "Open log" }));

  const log = newestLog((await theFake().task("todo-cli", "import-from-csv")).sessions);
  const dialog = screen.getByRole("dialog", { name: "Agent session" });
  expect([sentence, selectedTab(), within(dialog).queryByText(log) !== null]).toEqual(["Stopped for you: the agent exited with status 1 without reporting an outcome.", "Logs", true]);
});

it("should open all the activity from the side", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(within(aside()).getByRole("button", { name: "See all activity" }));

  expect([selectedTab(), activityTexts(panel("Activity"))[0]]).toEqual(["Activity", "Stopped for you: the planner has questions."]);
});

it("should keep the selected tab while the task updates", async () => {
  const user = await renderApp();
  await openTask(user, JSON_FLAG);
  await user.click(screen.getByRole("tab", { name: "Activity" }));

  theFake().setTitle("todo-cli", "export-list-as-json", "JSON output for scripts");

  await waitFor(() => expect(screen.getByTitle(JSON_FLAG)).toHaveTextContent("JSON output for scripts"));
  expect(selectedTab()).toEqual("Activity");
});

it("should keep the selected tab and the plan file chosen if a read of the task fails", async () => {
  const user = await renderApp();
  await openTask(user, PRIORITY);
  await user.click(screen.getByRole("tab", { name: "Plan" }));
  await user.click(within(panel("Plan")).getByRole("tab", { name: "tasks.md · 3/4" }));

  theFake().refuse("task", new Refusal("the factory is restarting"));
  theFake().setTitle("todo-cli", "priority-levels", "Priorities");
  await screen.findByText("the factory is restarting");
  theFake().allow("task");
  theFake().setTitle("todo-cli", "priority-levels", "Priority levels");
  await screen.findByRole("tablist", { name: "Task views" });

  expect([selectedTab(), within(panel("Plan")).getByRole("tab", { selected: true }).textContent]).toEqual(["Plan", "tasks.md · 3/4"]);
});

it("should select the plan when the plan is written", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  onTestFinished(() => {
    vi.useRealTimers();
  });
  await theFake().feedback("todo-cli", "add-due-dates", "Accept words like tomorrow");
  const user = await renderApp(userEvent.setup({ advanceTimers: vi.advanceTimersByTime }));
  await openTask(user, DUE_DATES);
  await user.click(screen.getByRole("tab", { name: "Logs" }));

  await act(async () => {
    await vi.advanceTimersByTimeAsync(6000);
  });

  await waitFor(() => expect(selectedTab()).toEqual("Plan"));
});

it("should select the overview when the task starts waiting on you", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  onTestFinished(() => {
    vi.useRealTimers();
  });
  await theFake().plan("todo-cli", "archive-done-todos");
  const user = await renderApp(userEvent.setup({ advanceTimers: vi.advanceTimersByTime }));
  await openTask(user, ARCHIVE);
  await user.click(screen.getByRole("tab", { name: "Activity" }));

  await act(async () => {
    await vi.advanceTimersByTimeAsync(6000);
  });

  expect(await within(await screen.findByRole("tabpanel", { name: "Overview" })).findByRole("heading", { level: 1, name: "The agent has 2 questions" })).toBeInTheDocument();
});

it("should move between tabs with the arrow keys", async () => {
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  const seen: [string | null | undefined, string, string | null, string[]][] = [];
  const look = () =>
    seen.push([
      document.activeElement?.textContent,
      selectedTab(),
      screen.getAllByRole("tabpanel")[0]?.getAttribute("aria-label") ?? null,
      within(screen.getByRole("tablist", { name: "Task views" }))
        .getAllByRole("tab")
        .filter((tab) => tab.getAttribute("tabindex") === "0")
        .map((tab) => tab.textContent ?? ""),
    ]);
  screen.getByRole("tab", { name: "Plan" }).focus();

  for (const key of ["{ArrowRight}", "{ArrowLeft}", "{End}", "{ArrowRight}", "{ArrowLeft}", "{Home}"]) {
    await user.keyboard(key);
    look();
  }

  expect(seen).toEqual([
    ["Questions · 1", "Questions · 1", "Questions", ["Questions · 1"]],
    ["Plan", "Plan", "Plan", ["Plan"]],
    ["Logs", "Logs", "Logs", ["Logs"]],
    ["Overview", "Overview", "Overview", ["Overview"]],
    ["Logs", "Logs", "Logs", ["Logs"]],
    ["Overview", "Overview", "Overview", ["Overview"]],
  ]);
});

it("should answer a blocked task from the overview", async () => {
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.type(within(panel("Overview")).getByLabelText("Comment for the agent (optional)"), "Remove the unused import");
  await user.click(within(panel("Overview")).getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByText("Answer sent. An agent resumed building.")).toHaveRole("status");
  expect(screen.getByRole("button", { name: "New task" })).toBeInTheDocument();
  const detail = await theFake().task("todo-cli", "shell-completions");
  expect([detail.task.blocked, detail.task.failed_gates, detail.task.agent_running, [...detail.history].reverse().find((entry) => entry.event === "answered")?.note]).toEqual([
    null,
    0,
    true,
    "Remove the unused import",
  ]);
});

it("should keep the answer to a blocked task while another tab is open", async () => {
  const user = await renderApp();
  await openTask(user, COMPLETIONS);
  await user.type(within(panel("Overview")).getByLabelText("Comment for the agent (optional)"), "Remove the unused import");
  await user.upload(within(panel("Overview")).getByLabelText("Add images"), image("error.png"));

  await user.click(screen.getByRole("tab", { name: "Activity" }));
  await user.click(screen.getByRole("tab", { name: "Overview" }));

  expect([
    within(panel("Overview")).getByLabelText("Comment for the agent (optional)"),
    within(panel("Overview")).getAllByRole("img").map((thumbnail) => thumbnail.getAttribute("alt")),
  ]).toEqual([expect.objectContaining({ value: "Remove the unused import" }), ["error.png"]]);
});

it("should answer a blocked task with the images picked", async () => {
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.upload(within(panel("Overview")).getByLabelText("Add images"), image("error.png"));
  await user.click(screen.getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByText("Answer sent. An agent resumed building.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "shell-completions");
  expect([detail.task.blocked, detail.attachments.map((attachment) => attachment.name)]).toEqual([null, ["01-error.png"]]);
});

it("should keep the comment and the images if an image is refused", async () => {
  theFake().refuse("attach", new Refusal("cannot attach images to a task in building"));
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.type(screen.getByLabelText("Comment for the agent (optional)"), "See the error");
  await user.upload(within(panel("Overview")).getByLabelText("Add images"), image("error.png"));
  await user.click(screen.getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("cannot attach images to a task in building");
  expect([
    screen.getByLabelText("Comment for the agent (optional)"),
    within(panel("Overview")).getAllByRole("img").map((thumbnail) => thumbnail.getAttribute("alt")),
    (await boardTask("shell-completions")).blocked,
  ]).toEqual([expect.objectContaining({ value: "See the error" }), ["error.png"], expect.any(String)]);
});

it("should fail to answer a blocked task if the factory refuses", async () => {
  theFake().refuse("answer", new Refusal("task is not blocked"));
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.click(screen.getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("task is not blocked");
  expect(screen.getByRole("button", { name: "Answer and resume building" })).toBeEnabled();
});

it("should show a plan gap as the question to decide", async () => {
  await sendBackForAPlanGap();
  const user = await renderApp();

  await openTask(user, PRIORITY);

  const overview = panel("Overview");
  expect([
    within(overview).queryByRole("heading", { level: 1 })?.textContent,
    within(overview).queryByRole("heading", { name: "To decide" })?.closest("section")?.textContent,
    within(overview).queryByText(CODE_KEPT) !== null,
    within(overview).queryByRole("button", { name: "Run the checks now" }),
    within(overview).queryByRole("region", { name: "Your decision" }) !== null,
    screen.queryByRole("heading", { name: "Agent sessions" }),
  ]).toEqual([`Sent back from Verification: the plan must change`, `To decide${REASON}`, true, null, true, null]);
});

it("should send the decision on a plan gap to the planner", async () => {
  await sendBackForAPlanGap();
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await user.type(screen.getByLabelText("Your decision for the planner"), "Keep --priority, the name the repo uses");
  await user.click(screen.getByRole("button", { name: "Send decision, plan again" }));

  expect(await screen.findByText("Decision sent. An agent resumed planning.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "priority-levels");
  const answered = [...detail.history].reverse().find((entry) => entry.event === "answered");
  expect([detail.task.phase, detail.task.blocked, answered?.note]).toEqual(["planning", null, "Keep --priority, the name the repo uses"]);
});

it("should fail to send a decision on a plan gap if none is written", async () => {
  await sendBackForAPlanGap();
  const user = await renderApp();
  await openTask(user, PRIORITY);
  const send = screen.getByRole("button", { name: "Send decision, plan again" });
  const empty = send.hasAttribute("disabled");

  await user.type(screen.getByLabelText("Your decision for the planner"), "   ");
  await user.click(send);

  expect([empty, send.hasAttribute("disabled"), (await boardTask("priority-levels")).blocked]).toEqual([true, true, `plan gap: ${REASON}`]);
});

it("should show the task loading", () => {
  renderInApp(<TaskScreen slug="add-due-dates" project={emptyProject()} />);

  expect(screen.getByText("Loading…")).toBeInTheDocument();
});

it("should fail to show a task the factory cannot read", async () => {
  theFake().refuse("task", new Refusal("task 'add-due-dates' has a broken task.toml"));

  renderInApp(<TaskScreen slug="add-due-dates" project={emptyProject()} />);

  expect(await screen.findByText("task 'add-due-dates' has a broken task.toml")).toBeInTheDocument();
});

it("should go back to the board", async () => {
  const { asked, getByRole } = renderInApp(<TaskScreen slug="add-due-dates" project={emptyProject()} />);

  getByRole("button", { name: "Board" }).click();

  expect(asked.routes).toEqual([{ name: "board" }]);
});

it("should show the task's number in the header", async () => {
  const user = await renderApp();
  const due = await boardTask("add-due-dates");

  await openTask(user, DUE_DATES);

  expect(screen.getByTitle(DUE_DATES).textContent).toBe(`#${due.number} ${DUE_DATES.replace(/\.$/, "")}.`.replace(/\.\.$/, "."));
  expect(due.number).not.toBeNull();
});

const CODE_KEPT = "The code built so far stays in the worktree. The planner changes the plan from your decision, and the work goes on from that code.";

/** An inline comment done, a bot's comment made a follow-up, and one waiting. */
const REVIEW_COMMENTS: readonly Comment[] = [
  {
    id: "r12",
    kind: "inline",
    author: "alice",
    bot: false,
    path: "src/todo.rs",
    line: 42,
    body: "Call it created_at.",
    created_at: "2026-12-04T10:00:00Z",
    outcome: { kind: "done", note: "renamed" },
  },
  {
    id: "c7",
    kind: "conversation",
    author: "coderabbit",
    bot: true,
    body: "Export as CSV too?",
    created_at: "2026-12-04T10:05:00Z",
    outcome: { kind: "follow-up", note: "split later", follow_up: "export-todos-csv" },
  },
  { id: "c8", kind: "conversation", author: "bob", bot: false, body: "Looks good, one nit.", created_at: "2026-12-04T10:10:00Z" },
];

const REASON = "the plan must answer: The flag is --priority, the plan says --prio";

/** Decides `priority-levels`' findings so that the plan must change: its
 * verification agent sends it back to planning for a plan gap. */
async function sendBackForAPlanGap(): Promise<void> {
  await theFake().answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "plan" }, comment: "" });
}

/** The labels of the task's tabs, in order. */
function tabLabels(): string[] {
  return within(screen.getByRole("tablist", { name: "Task views" }))
    .getAllByRole("tab")
    .map((tab) => tab.textContent ?? "");
}

/** The label of the task's tab selected. */
function selectedTab(): string {
  return within(screen.getByRole("tablist", { name: "Task views" })).getByRole("tab", { selected: true }).textContent ?? "";
}

/** The task's panel named `name`. */
function panel(name: string): HTMLElement {
  return screen.getByRole("tabpanel", { name });
}

function aside(): HTMLElement {
  return screen.getByRole("complementary");
}

/** The activity's items in `within`, the latest first, without the attempts of a group. */
function activityRows(within: HTMLElement): HTMLElement[] {
  return Array.from(within.querySelectorAll<HTMLElement>(".activity-day > .activity-list > li"));
}

/** What each item of the activity in `within` says. */
function activityTexts(within: HTMLElement): string[] {
  return activityRows(within).map((row) => row.querySelector(".activity-text")?.textContent ?? "");
}

/** The activity in `within` by day: each heading, and each item's time, who acted and what it says. */
function days(within: HTMLElement): [string, string[][]][] {
  return Array.from(within.querySelectorAll(".activity-day")).map((day) => [
    day.querySelector("h3")?.textContent ?? "",
    Array.from(day.querySelectorAll(":scope > .activity-list > li")).map((row) => [".when", ".actor", ".activity-text"].map((part) => row.querySelector(part)?.textContent ?? "")),
  ]);
}

/** The log of the newest of `sessions`. */
function newestLog(sessions: readonly AgentSession[]): string {
  return sessions[sessions.length - 1]?.log ?? "";
}

function image(name: string): File {
  return new File([new Uint8Array([137, 80, 78, 71])], name, { type: "image/png" });
}

function emptyProject(): ProjectBoard {
  return { name: "todo-cli", repository: "~/todo-cli", readiness: READY, tasks: [], error: null };
}
