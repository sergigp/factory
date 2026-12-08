import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { expect, it, onTestFinished, vi } from "vitest";
import { Refusal, type AgentSession, type Comment, type ProjectBoard } from "../api/factory";
import { READY, WITHOUT_PLAYBOOKS, boardProject, boardTask, startNewFake, theFake } from "../test-support/fake-board";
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
const TAGS = "Tag a todo and list by tag.";

it("should show the state card, the documents and the side", async () => {
  await theFake().build("todo-cli", "add-due-dates");
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  expect([
    screen.getByRole("region", { name: "Agent running" }) !== null,
    current(),
    within(aside()).getByRole("heading", { level: 1 }).textContent,
  ]).toEqual([true, "Your request", expect.stringMatching(/^#\d+ Set a due date/)]);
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

it("should walk through what waits on you", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);
  const steps = [screen.getByText(/waiting on you$/, { selector: "header span" }).textContent];

  for (let step = 0; step < 8; step += 1) {
    await user.click(screen.getByRole("button", { name: "Next ›" }));
    await screen.findByRole("heading", { name: "Activity" });
    steps.push(screen.getByText(/waiting on you$/, { selector: "header span" }).textContent);
  }

  expect(steps).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 1].map((place) => `${place} of 8 waiting on you`));
});

it("should offer the next task from one that does not wait", async () => {
  const user = await renderApp();
  await openTask(user, JSON_FLAG);

  await user.click(screen.getByRole("button", { name: "Next task ›" }));

  expect(await screen.findByTitle(CONFIG)).toBeInTheDocument();
});

it("should hide next if no other task waits", async () => {
  const onlyThis = { ...emptyProject(), tasks: [await boardTask("add-due-dates")] };
  const only = renderInApp(<TaskScreen slug="add-due-dates" project={onlyThis} />);
  await screen.findByRole("heading", { name: "Activity" });
  const shown = [screen.getByRole("banner").textContent?.includes("1 of 1 waiting on you"), screen.queryByRole("button", { name: /^Next/ })];
  only.unmount();

  renderInApp(<TaskScreen slug="add-due-dates" project={emptyProject()} />);
  await screen.findByRole("heading", { name: "Activity" });

  expect([...shown, screen.queryByRole("button", { name: /^Next/ })]).toEqual([true, null, null]);
});

it("should go back to the archive from an archived task", async () => {
  const { asked } = renderInApp(<TaskScreen slug="add-done-command" project={emptyProject()} from="archive" />);

  await userEvent.click(screen.getByRole("button", { name: "Archive" }));

  expect(asked.routes).toEqual([{ name: "archive" }]);
});

it("should show a question in the needs you card", async () => {
  const user = await renderApp();

  await openTask(user, CONFIG);

  const card = needsYou();
  expect([
    within(card).getByText("Needs you · planning is paused") !== null,
    within(card).getByText(/^asked .* ago · questions 2–4$/) !== null,
    within(card).getAllByRole("radio").length > 3,
    within(card).getAllByText("· recommended").length,
    Array.from(card.querySelectorAll("details")).every((details) => !details.open),
  ]).toEqual([true, true, true, expect.any(Number), true]);
});

it("should send the recommended answer and go back to the board", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(screen.getByRole("button", { name: "Send answers, resume planning" }));

  expect(await screen.findByText("Answers sent. An agent resumed planning.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "config-file-support");
  expect(detail.questions.map((question) => [question.status, question.answer === question.recommendation])).toContainEqual(["answered", true]);
  expect(screen.getByRole("button", { name: "New task" })).toBeInTheDocument();
});

it("should open the earlier answers", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(screen.getByRole("button", { name: "1 earlier answer" }));

  expect(current()).toMatch(/^Questions/);
});

it("should add a note and an image to an answer", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);

  await user.click(screen.getByRole("button", { name: "Add a note or image" }));
  await user.type(screen.getByLabelText("Anything else for the agent? (optional)"), "Keep it small");
  await user.upload(within(needsYou()).getByLabelText("Add images"), image("note.png"));
  await user.click(screen.getByRole("button", { name: "Send answers, resume planning" }));

  expect(await screen.findByText("Answers sent. An agent resumed planning.")).toHaveRole("status");
  expect((await theFake().task("todo-cli", "config-file-support")).attachments.map((attachment) => attachment.name)).toEqual(["01-note.png"]);
});

it("should start fresh when the need changes", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);
  await user.click(screen.getByRole("button", { name: "Add a note or image" }));

  await theFake().answer("todo-cli", "config-file-support", { questions: { Q2: "a", Q3: "a", Q4: "a" }, findings: {}, comment: "" });

  await screen.findByRole("region", { name: "Agent running" });
  expect(screen.queryByLabelText("Anything else for the agent? (optional)")).not.toBeInTheDocument();
});

it("should decide findings from the needs you card", async () => {
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await user.click(within(needsYou()).getByRole("button", { name: /^Send decisions/ }));

  expect(await screen.findByText(/^Decisions sent\./)).toHaveRole("status");
});

it("should approve the plan from the needs you card", async () => {
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  const before = [within(needsYou()).getByText("Needs you · the plan waits for your verdict") !== null, current()];

  await user.click(within(needsYou()).getByRole("button", { name: "Approve plan, start building" }));

  expect(await screen.findByText("Plan approved. An agent started building.")).toHaveRole("status");
  expect([before, (await boardTask("add-due-dates")).phase]).toEqual([[true, "Proposal"], "building"]);
});

it("should send the plan back with feedback and images", async () => {
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  expect(screen.getByRole("button", { name: "Send feedback, plan again" })).toBeDisabled();

  await user.type(screen.getByLabelText("Or send it back"), "Like this mockup");
  await user.upload(within(needsYou()).getByLabelText("Add images"), image("mockup.png"));
  await user.click(screen.getByRole("button", { name: "Send feedback, plan again" }));

  expect(await screen.findByText("Feedback sent. The task is back in Planning.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "add-due-dates");
  expect([detail.task.phase, detail.attachments.map((attachment) => attachment.name)]).toEqual(["planning", ["01-mockup.png"]]);
});

it("should fail to approve the plan if the factory refuses", async () => {
  theFake().refuse("build", new Refusal("the plan does not validate"));
  const user = await renderApp();
  await openTask(user, DUE_DATES);

  await user.click(screen.getByRole("button", { name: "Approve plan, start building" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("the plan does not validate");
  expect(screen.getByRole("button", { name: "Approve plan, start building" })).toBeEnabled();
});

it("should approve a pull request from the needs you card", async () => {
  const approve = vi.spyOn(theFake(), "approve").mockResolvedValue(await boardTask("todo-templates"));
  onTestFinished(() => approve.mockRestore());
  const user = await renderApp();
  await openTask(user, "Start a todo from a saved template.");

  await user.click(within(needsYou()).getByRole("button", { name: "Approve" }));

  expect(await within(needsYou()).findByRole("button", { name: "Approved, merging soon" })).toBeDisabled();
  expect(approve.mock.calls).toEqual([["todo-cli", "todo-templates"]]);
});

it("should close a task blocked in merging if merged", async () => {
  theFake().setTask("yarrtube", "cache-channel-thumbnails", { phase: "merging", blocked: "merge failed: Head branch was modified", waits_on: "human" });
  const { asked } = renderInApp(<TaskScreen slug="cache-channel-thumbnails" project={await boardProject("yarrtube")} />, "yarrtube");

  await userEvent.click(await screen.findByRole("button", { name: "Close if merged" }));

  await waitFor(() => expect(asked.notices).toEqual(["Pull request merged. Task closed."]));
});

it("should answer a blocked task from the needs you card", async () => {
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.type(within(needsYou()).getByLabelText("Comment for the agent (optional)"), "Remove the unused import");
  await user.click(within(needsYou()).getByRole("button", { name: "Answer and resume building" }));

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

it("should answer a blocked task with the images picked", async () => {
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.upload(within(needsYou()).getByLabelText("Add images"), image("error.png"));
  await user.click(screen.getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByText("Answer sent. An agent resumed building.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "shell-completions");
  expect([detail.task.blocked, detail.attachments.map((attachment) => attachment.name)]).toEqual([null, ["01-error.png"]]);
});

it("should keep the comment and the images if an image is refused", async () => {
  theFake().refuse("attach", new Refusal("cannot attach images to a task in building"));
  const { blocked } = await boardTask("shell-completions");
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.type(screen.getByLabelText("Comment for the agent (optional)"), "See the error");
  await user.upload(within(needsYou()).getByLabelText("Add images"), image("error.png"));
  await user.click(screen.getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("cannot attach images to a task in building");
  expect([
    screen.getByLabelText<HTMLTextAreaElement>("Comment for the agent (optional)").value,
    within(needsYou()).getAllByRole("img").map((thumbnail) => thumbnail.getAttribute("alt")),
    (await boardTask("shell-completions")).blocked,
  ]).toEqual(["See the error", ["error.png"], blocked]);
});

it("should fail to answer a blocked task if the factory refuses", async () => {
  theFake().refuse("answer", new Refusal("task is not blocked"));
  const user = await renderApp();
  await openTask(user, COMPLETIONS);

  await user.click(screen.getByRole("button", { name: "Answer and resume building" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("task is not blocked");
  expect(screen.getByRole("button", { name: "Answer and resume building" })).toBeEnabled();
});

it("should decide a plan gap from the needs you card", async () => {
  await sendBackForAPlanGap();
  const user = await renderApp();

  await openTask(user, PRIORITY);

  const overview = needsYou();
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

it("should show the running agent with its live tail", async () => {
  const user = await renderApp();
  await openTask(user, JSON_FLAG);
  const card = screen.getByRole("region", { name: "Agent running" });

  expect(await within(card).findByRole("list", { name: "Live tail" })).toBeInTheDocument();
  expect([
    within(card).getByText(/^Building agent running/).textContent,
    within(card).getByText("You'll be asked only if the build gets stuck.") !== null,
    screen.queryByRole("button", { name: "Stop agent" }),
  ]).toEqual([expect.stringMatching(/^Building agent running · .*plan task 3 of 5$/), true, null]);
});

it("should open the full log", async () => {
  const user = await renderApp();
  await openTask(user, JSON_FLAG);

  await user.click(screen.getByRole("button", { name: "Full log" }));

  expect(screen.getByRole("dialog", { name: "Agent session" })).toBeInTheDocument();
});

it("should stop following the log once the agent ends", async () => {
  const user = await renderApp();
  await openTask(user, JSON_FLAG);
  const log = (await boardTask("export-list-as-json")).current_log ?? "";
  const following = () => theFake().following("todo-cli", "export-list-as-json", log);
  await waitFor(() => expect(following()).toBe(1));
  const detail = await theFake().task("todo-cli", "export-list-as-json");
  const read = vi.spyOn(theFake(), "task").mockResolvedValue({ ...detail, task: { ...detail.task, agent_running: false, current_log: null } });
  onTestFinished(() => read.mockRestore());

  theFake().setTitle("todo-cli", "export-list-as-json", "JSON");

  await waitFor(() => expect(screen.queryByRole("region", { name: "Agent running" })).not.toBeInTheDocument());
  expect(following()).toBe(0);
});

it("should start planning a backlog task and stay", async () => {
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  await user.click(screen.getByRole("button", { name: "Start planning" }));

  expect(await screen.findByRole("region", { name: "Agent running" })).toBeInTheDocument();
});

it("should not start planning while the project is not ready", async () => {
  theFake().setReadiness("todo-cli", WITHOUT_PLAYBOOKS);
  const user = await renderApp();
  await openTask(user, ARCHIVE);

  const card = screen.getByRole("region", { name: "Not started" });
  expect([
    within(card).getByRole("button", { name: "Start planning" }).hasAttribute("disabled"),
    within(card).getAllByRole("listitem").map((item) => item.textContent),
    screen.queryByRole("navigation", { name: "Documents" }),
  ]).toEqual([true, WITHOUT_PLAYBOOKS.missing, null]);
});

it("should bring back the request of a backlog task after all activity", async () => {
  const user = await renderApp();
  await openTask(user, ARCHIVE);
  await user.click(within(aside()).getByRole("button", { name: "All activity ▸" }));
  const opened = within(screen.getByRole("main")).queryByRole("heading", { name: "Activity" }) !== null;

  await user.click(screen.getByRole("button", { name: "‹ Your request" }));

  expect([
    opened,
    within(screen.getByRole("main")).queryByRole("heading", { name: "Your request" }) !== null,
    screen.queryByRole("button", { name: "‹ Your request" }),
  ]).toEqual([true, true, null]);
});

it("should start the agent of an idle task", async () => {
  theFake().setScheduler(EMPTY_QUEUE);
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "1 waiting in yarrtube" }));
  await openTask(user, "Retry a failed download three times before giving up.");

  await user.click(within(standing()).getByRole("button", { name: "Start agent" }));

  expect(await screen.findByRole("region", { name: "Agent running" })).toBeInTheDocument();
});

it("should say the project is not ready", async () => {
  theFake().setReadiness("yarrtube", WITHOUT_PLAYBOOKS);
  theFake().setScheduler(EMPTY_QUEUE);
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "1 waiting in yarrtube" }));

  await openTask(user, "Retry a failed download three times before giving up.");

  expect([
    within(standing()).getByRole("heading").textContent,
    within(standing()).getAllByRole("listitem").map((item) => item.textContent),
    screen.queryByRole("button", { name: "Start agent" }),
  ]).toEqual(["The project is not ready", WITHOUT_PLAYBOOKS.missing, null]);
});

it("should say where a queued task waits", async () => {
  const entry = (task: string) => ({ project: "todo-cli", task, waiting_since: "2026-12-04T10:00:00Z", paused: false, problem: null });
  theFake().setScheduler({ max_agents: 1, running: [], queue: [entry("todo-notes"), entry("undo-last-command")], usage_limit_resets_at: null });
  renderInApp(<TaskScreen slug="undo-last-command" project={await boardProject("todo-cli")} />);

  expect(await screen.findByText("2 of 2 in the queue. An agent starts on it when one is free.")).toBeInTheDocument();
});

it("should check a task in review now", async () => {
  const run = vi.spyOn(theFake(), "run");
  onTestFinished(() => run.mockRestore());
  renderInApp(<TaskScreen slug="sort-by-created-date" project={await boardProject("todo-cli")} />);

  await userEvent.click(await screen.findByRole("button", { name: "Check now" }));

  await waitFor(() => expect(run.mock.calls).toEqual([["todo-cli", "sort-by-created-date"]]));
});

it("should say where a closed task stands", async () => {
  const user = await renderApp();

  await openTask(user, "Pin a todo to the top of the list.");

  expect(standing().querySelector("p")?.textContent).toMatch(/^Closed/);
});

it("should offer no move on an archived task", async () => {
  renderInApp(<TaskScreen slug="add-done-command" project={emptyProject()} />);

  const card = await screen.findByRole("region", { name: "Where it stands" });

  expect(within(card).queryAllByRole("button")).toEqual([]);
});

it("should list only the documents a task has with their counts", async () => {
  const user = await renderApp();

  await openTask(user, JSON_FLAG);

  await waitFor(() =>
    expect(documentRows()).toEqual(["Your request", "Proposal", "Design", "Specs 1", "Tasks 2 of 5", "Checks not run yet", expect.stringMatching(/^Cost and tokens /), "Sessions and logs 2", "Activity"]),
  );
});

it("should open on the proposal of a plan waiting for approval", async () => {
  const user = await renderApp();

  await openTask(user, DUE_DATES);

  expect(current()).toBe("Proposal");
});

it("should open on your request otherwise", async () => {
  const user = await renderApp();

  await openTask(user, CONFIG);

  expect(current()).toBe("Your request");
});

it("should keep the selected document while the task updates", async () => {
  const user = await renderApp();
  await openTask(user, JSON_FLAG);
  await select(user, "Activity");

  theFake().setTitle("todo-cli", "export-list-as-json", "JSON output for scripts");

  await waitFor(() => expect(screen.getByTitle(JSON_FLAG)).toHaveTextContent("JSON output for scripts"));
  expect(current()).toBe("Activity");
});

it("should keep the selected document if a read of the task fails", async () => {
  const user = await renderApp();
  await openTask(user, PRIORITY);
  await select(user, "Design");

  theFake().refuse("task", new Refusal("the factory is restarting"));
  theFake().setTitle("todo-cli", "priority-levels", "Priorities");
  await screen.findByText("the factory is restarting");
  theFake().allow("task");
  theFake().setTitle("todo-cli", "priority-levels", "Priority levels");
  await screen.findByRole("navigation", { name: "Documents" });

  expect(current()).toBe("Design");
});

it("should select the proposal when the plan is written", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  onTestFinished(() => {
    vi.useRealTimers();
  });
  await theFake().feedback("todo-cli", "add-due-dates", "Accept words like tomorrow");
  const user = await renderApp(userEvent.setup({ advanceTimers: vi.advanceTimersByTime }));
  await openTask(user, DUE_DATES);
  await select(user, "Sessions and logs");

  await act(async () => {
    await vi.advanceTimersByTimeAsync(6000);
  });

  await waitFor(() => expect(current()).toBe("Proposal"));
});

it("should fall back to your request when the document goes", async () => {
  const user = await renderApp();
  await openTask(user, PRIORITY);
  await select(user, "Design");
  const detail = await theFake().task("todo-cli", "priority-levels");
  const read = vi.spyOn(theFake(), "task").mockResolvedValue({ ...detail, plan_files: [] });
  onTestFinished(() => read.mockRestore());

  theFake().setTitle("todo-cli", "priority-levels", "Priorities");

  await waitFor(() => expect(current()).toBe("Your request"));
});

it("should show the task list grouped with its progress", async () => {
  const user = await renderApp();
  await openTask(user, JSON_FLAG);

  await select(user, "Tasks");

  const group = within(shownDocument("Tasks")).getByRole("region", { name: "Walking skeleton" });
  expect([
    within(group).getAllByRole("checkbox").map((box) => (box as HTMLInputElement).checked),
    within(shownDocument("Tasks")).getByRole("progressbar").getAttribute("value"),
  ]).toEqual([[true, true, false, false, false], "2"]);
});

it("should follow ticks while the agent builds", async () => {
  const user = await renderApp();
  await openTask(user, JSON_FLAG);
  await select(user, "Tasks");
  const detail = await theFake().task("todo-cli", "export-list-as-json");
  const plan_files = detail.plan_files.map((file) => ({ ...file, markdown: file.markdown.split("- [ ]").join("- [x]") }));
  const read = vi.spyOn(theFake(), "task").mockResolvedValue({ ...detail, plan_files });
  onTestFinished(() => read.mockRestore());

  theFake().setTitle("todo-cli", "export-list-as-json", "JSON");

  await waitFor(() => expect(documentRows()).toContain("Tasks 5 of 5"));
  expect(within(shownDocument("Tasks")).getByRole("progressbar").getAttribute("value")).toBe("5");
});

it("should list every question with its answer", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);

  await select(user, "Questions 3 open · 4");

  expect(within(shownDocument("Questions")).getAllByRole("listitem").map((row) => row.textContent)).toEqual([
    "Q1Where should the file live?In ~/.config/todo/, following XDG.",
    "Q2Which format should the config file use?Not answered yet",
    "Q3What wins when a flag and the config file disagree?Not answered yet",
    "Q4Which settings should the first version support?Not answered yet",
  ]);
});

it("should show the findings table", async () => {
  await theFake().answer("todo-cli", "priority-levels", { questions: {}, findings: { F2: "fix", F4: "leave" }, comment: "" });
  const user = await renderApp();

  await openTask(user, PRIORITY);

  await select(user, /^Findings/);

  const findings = within(shownDocument("Findings")).getByRole("heading", { name: "Findings of verification · 5" }).closest("section");
  expect(within(findings!).getAllByRole("row").map((row) => row.lastElementChild?.textContent)).toEqual(["Status", "Fixed", "To fix", "Fixed", "Left", "Left"]);
});

it("should list gate rounds in checks and say not run yet", async () => {
  const user = await renderApp();
  await openTask(user, JSON_FLAG);
  await select(user, /^Checks/);
  const none = within(shownDocument("Checks")).getByText("The checks have not run yet.") !== null;
  await user.click(screen.getByRole("button", { name: "Board" }));

  await openTask(user, COMPLETIONS);
  await select(user, /^Checks/);

  expect([none, (await within(shownDocument("Checks")).findAllByRole("button", { name: "Checks failed: lint" })).length > 0, screen.getByRole("button", { name: /^Checks 1 failing/ }) !== null]).toEqual([true, true, true]);
});

it("should say what the branch changes", async () => {
  const user = await renderApp();
  await openTask(user, TAGS);

  await select(user, "Changes 14 files");

  expect(within(shownDocument("Changes")).getByText("14 files changed, +220 −31")).toBeInTheDocument();
});

it("should show the pull request and its comments", async () => {
  const user = await renderApp();
  await openTask(user, TAGS);

  await select(user, "Pull request #48");

  const shown = shownDocument("Pull request");
  expect(await within(shown).findByRole("heading", { name: "Comments on the pull request · 2" })).toBeInTheDocument();
  expect(within(shown).getByRole("region", { name: "Pull request #48" })).toBeInTheDocument();
});

it("should list the comments of the pull request with their outcomes", async () => {
  theFake().setComments("todo-cli", "sort-by-created-date", REVIEW_COMMENTS);
  const user = await renderApp();

  await openTask(user, "A --sort created option on the list command.");
  await select(user, "Pull request #14");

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

  await userEvent.click(await screen.findByRole("button", { name: "Pull request #14" }));
  await userEvent.click(await screen.findByRole("button", { name: "Follow-up export-todos-csv: split later" }));

  expect(asked.routes).toEqual([{ name: "task", slug: "export-todos-csv" }]);
});

it("should show cost and tokens per phase", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const session = (phase: "planning" | "building", seconds: number, cost: number | null): AgentSession => ({
    at: "2026-12-01T10:00:00+00:00",
    phase,
    log: `logs/${phase}-${seconds}.jsonl`,
    ended: "the agent ended",
    seconds,
    outcome: "done",
    usage: cost === null ? null : { cost_usd: cost, output_tokens: 60_000, cache_write_tokens: 1_250_000 },
  });
  const read = vi.spyOn(theFake(), "task").mockResolvedValue({ ...detail, sessions: [session("planning", 300, 1.5), session("building", 3900, 7.4), session("planning", 420, 2.73), session("building", 0, null)] });
  onTestFinished(() => read.mockRestore());
  renderInApp(<TaskScreen slug="add-due-dates" project={emptyProject()} />);

  await userEvent.click(await screen.findByRole("button", { name: "Cost and tokens $11.63+" }));

  const rows = Array.from(shownDocument("Cost and tokens").querySelectorAll(".usage .usage-head")).map((row) => row.textContent);
  expect([rows, shownDocument("Cost and tokens").querySelector(".usage-tokens")?.textContent]).toEqual([
    ["Planning · 12 m · $4.23", "Building · 1 h 5 m · $7.40+", "Total · 1 h 17 m · $11.63+"],
    "120.0k output · 2.5M cache write",
  ]);
});

it("should list the timeline in sessions and logs", async () => {
  const user = await renderApp();
  await openTask(user, CONFIG);

  await select(user, /^Sessions and logs/);

  expect(await within(shownDocument("Sessions and logs")).findByRole("list", { name: "Timeline" })).toBeInTheDocument();
});

it("should list the activity by day", async () => {
  vi.useFakeTimers({ now: new Date(2026, 11, 4, 12, 0), toFake: ["Date"] });
  onTestFinished(() => {
    vi.useRealTimers();
  });
  startNewFake();
  await theFake().build("todo-cli", "add-due-dates");
  const user = await renderApp();
  await openTask(user, DUE_DATES);

  await select(user, "Activity");

  expect(days(shownDocument("Activity"))).toEqual([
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

  await select(user, "Activity");

  const activity = shownDocument("Activity");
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
  await select(user, "Activity");

  await user.click(within(shownDocument("Activity")).getByRole("button", { name: "Show attempts" }));

  const attempts = within(shownDocument("Activity")).getByRole("list", { name: "Attempts" });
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

  await select(user, "Activity");

  const activity = shownDocument("Activity");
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
  await select(user, "Activity");
  const feedbackRow = () => activityRows(shownDocument("Activity")).find((row) => row.textContent?.includes("You sent the plan back"));
  const seen = [feedbackRow()?.querySelector(".grow")?.textContent];

  await user.click(within(feedbackRow()!).getByRole("button", { name: "more" }));
  seen.push(feedbackRow()?.querySelector(".grow")?.textContent);
  await user.click(within(feedbackRow()!).getByRole("button", { name: "less" }));
  seen.push(feedbackRow()?.querySelector(".grow")?.textContent);

  expect(seen).toEqual([`You sent the plan back: ${feedback.slice(0, 140)}….more`, `You sent the plan back: ${feedback}.less`, `You sent the plan back: ${feedback.slice(0, 140)}….more`]);
});

it("should open a session's log without changing the document", async () => {
  await theFake().build("todo-cli", "add-due-dates");
  const user = await renderApp();
  await openTask(user, DUE_DATES);
  await select(user, "Activity");
  const session = activityRows(shownDocument("Activity")).find((row) => row.textContent?.includes("Building agent"));

  await user.click(within(session!).getByRole("button", { name: "Open log" }));

  const log = newestLog((await theFake().task("todo-cli", "add-due-dates")).sessions);
  const dialog = screen.getByRole("dialog", { name: "Agent session" });
  expect([current(), within(dialog).queryByText(log) !== null]).toEqual(["Activity", true]);
});

it("should open the log a note names", async () => {
  const user = await renderApp();
  await openTask(user, IMPORT);
  await select(user, "Activity");
  const stopped = activityRows(shownDocument("Activity")).find((row) => row.textContent?.includes("Stopped for you"));
  const sentence = stopped?.querySelector(".activity-text")?.textContent;

  await user.click(within(stopped!).getByRole("button", { name: "Open log" }));

  const log = newestLog((await theFake().task("todo-cli", "import-from-csv")).sessions);
  const dialog = screen.getByRole("dialog", { name: "Agent session" });
  expect([sentence, current(), within(dialog).queryByText(log) !== null]).toEqual(["Stopped for you: the agent exited with status 1 without reporting an outcome.", "Activity", true]);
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

it("should go back to the board", () => {
  const { asked, getByRole } = renderInApp(<TaskScreen slug="add-due-dates" project={emptyProject()} />);

  getByRole("button", { name: "Board" }).click();

  expect(asked.routes).toEqual([{ name: "board" }]);
});

/** A scheduler with nothing queued: yarrtube's idle task shows in its Needs
 * you, not in the queue. */
const EMPTY_QUEUE = { max_agents: 2, running: [], queue: [], usage_limit_resets_at: null };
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

function needsYou(): HTMLElement {
  return screen.getByRole("region", { name: "Needs you" });
}

function standing(): HTMLElement {
  return screen.getByRole("region", { name: "Where it stands" });
}

function documents(): HTMLElement {
  return screen.getByRole("navigation", { name: "Documents" });
}

/** What each row of the list "Documents" says. */
function documentRows(): string[] {
  return within(documents())
    .getAllByRole("button")
    .map((row) => row.textContent ?? "");
}

/** The label of the document selected, without its count. */
function current(): string {
  return documents().querySelector('[aria-current="true"] span')?.textContent ?? "";
}

/** Selects a document by its row's name: its label, and its count if it has one. */
async function select(user: UserEvent, name: string | RegExp): Promise<void> {
  const exact = typeof name === "string" ? new RegExp(`^${name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}( [^a-z].*)?$`) : name;
  await user.click(await within(documents()).findByRole("button", { name: exact }));
}

/** The card of the document shown. */
function shownDocument(name: string): HTMLElement {
  return screen.getByRole("article", { name });
}

