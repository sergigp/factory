import { act, fireEvent, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { Refusal } from "../api/factory";
import { theFake } from "../test-support/fake-board";
import { openTask, renderApp } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { LogDialog } from "./LogDialog";

it("should show the transcript of a session log", async () => {
  const user = await renderApp();
  await openTask(user, "Generate shell completions for bash, zsh and fish.");
  await user.click(screen.getByRole("button", { name: "Activity" }));
  theFake().hold("followLog");

  await user.click(screen.getAllByRole("button", { name: "Open log" })[0]!);
  const dialog = screen.getByRole("dialog", { name: "Agent session" });

  expect(dialog).toHaveTextContent("20261201T115800Z-building.jsonl");
  expect(within(dialog).getByText("Loading…")).toBeInTheDocument();
  act(() => theFake().release("followLog"));
  expect(await within(dialog).findByText("1m 15s · 3 turns · $0.42")).toBeInTheDocument();
  expect(entriesOf(dialog)).toEqual([
    "Building: reading the plan.",
    "Read openspec/changes/shell-completions/tasks.md",
    "Bash cargo test",
    "The tests pass.",
  ]);
  expect(within(dialog).queryByText("Loading…")).not.toBeInTheDocument();
  await vi.waitFor(() => expect(within(dialog).queryByText("Live")).not.toBeInTheDocument());
});

it("should open a tool call to its input and result", async () => {
  const user = userEvent.setup();
  renderInApp(<LogDialog slug="shell-completions" log="20261201T115800Z-building.jsonl" onClose={() => undefined} />);
  await screen.findByText("1m 15s · 3 turns · $0.42");
  const call = screen.getByRole("button", { name: "Bash cargo test" });

  expect(call).toHaveAttribute("aria-expanded", "false");
  expect(screen.queryByLabelText("Input")).not.toBeInTheDocument();

  await user.click(call);

  expect(call).toHaveAttribute("aria-expanded", "true");
  expect(screen.getByLabelText("Input").textContent).toEqual('{\n  "command": "cargo test"\n}');
  expect(screen.getByLabelText("Result").textContent).toEqual("exit code 101");
  expect(call.closest(".transcript-tool")).toHaveClass("danger");

  await user.click(call);

  expect(screen.queryByLabelText("Input")).not.toBeInTheDocument();
});

it("should show the raw log when Raw is on", async () => {
  const user = userEvent.setup();
  const log = "20261201T115800Z-building.jsonl";
  renderInApp(<LogDialog slug="shell-completions" log={log} onClose={() => undefined} />);
  await screen.findByText("1m 15s · 3 turns · $0.42");

  await user.click(screen.getByRole("button", { name: "Raw" }));

  expect(screen.getByRole("button", { name: "Raw" })).toHaveAttribute("aria-pressed", "true");
  expect(screen.getByLabelText(`Log ${log}`).textContent).toEqual((await linesOf("shell-completions", log)).join("\n"));
  expect(screen.queryByRole("list", { name: "Transcript" })).not.toBeInTheDocument();

  await user.click(screen.getByRole("button", { name: "Raw" }));

  expect(screen.getByRole("list", { name: "Transcript" })).toBeInTheDocument();
  expect(screen.queryByLabelText(`Log ${log}`)).not.toBeInTheDocument();
});

it("should add lines of a session at work as they come and say Live", async () => {
  const log = "logs/20261201T114600-building.jsonl";
  renderInApp(<LogDialog slug="export-list-as-json" log={log} onClose={() => undefined} />);
  await followed("export-list-as-json", log);

  act(() =>
    theFake().writeLog("todo-cli", "export-list-as-json", log, JSON.stringify({ type: "assistant", message: { content: [{ type: "tool_use", id: "t9", name: "Bash", input: { command: "cargo build" } }] } })),
  );

  const call = await screen.findByRole("button", { name: "Bash cargo build" });
  expect(within(call.closest(".transcript-tool") as HTMLElement).getByText("at work")).toBeInTheDocument();
  expect(screen.getByText("Live")).toBeInTheDocument();
});

it("should keep the newest line in view unless scrolled up", async () => {
  const log = "logs/20261201T114600-building.jsonl";
  renderInApp(<LogDialog slug="export-list-as-json" log={log} onClose={() => undefined} />);
  await followed("export-list-as-json", log);
  const view = scrollable(screen.getByRole("log", { name: "Session log" }), { height: 200, content: 1000 });

  act(() => theFake().writeLog("todo-cli", "export-list-as-json", log, "one more line"));

  expect(view.element.scrollTop).toEqual(1000);

  view.element.scrollTop = 300;
  fireEvent.scroll(view.element);
  view.content = 1200;
  act(() => theFake().writeLog("todo-cli", "export-list-as-json", log, "and another"));

  expect(view.element.scrollTop).toEqual(300);
});

it("should stop following when closed", async () => {
  const log = "logs/20261201T114600-building.jsonl";
  const { unmount } = renderInApp(<LogDialog slug="export-list-as-json" log={log} onClose={() => undefined} />);
  await followed("export-list-as-json", log);

  unmount();

  expect(theFake().following("todo-cli", "export-list-as-json", log)).toEqual(0);
});

it("should keep what was read when following fails", async () => {
  const log = "logs/20261201T114600-building.jsonl";
  renderInApp(<LogDialog slug="export-list-as-json" log={log} onClose={() => undefined} />);
  await followed("export-list-as-json", log);

  act(() => theFake().breakLog("todo-cli", "export-list-as-json", log, "the factory server at http://lab:7777 does not answer"));

  expect(screen.getByText("the factory server at http://lab:7777 does not answer")).toHaveClass("notice", "danger");
  expect(screen.getByRole("button", { name: "Bash cargo test" })).toBeInTheDocument();
  expect(screen.queryByText("Live")).not.toBeInTheDocument();
});

it("should close", async () => {
  const user = await renderApp();
  await openTask(user, "Generate shell completions for bash, zsh and fish.");
  await user.click(screen.getByRole("button", { name: "Activity" }));
  await user.click(screen.getAllByRole("button", { name: "Open log" })[0]!);

  await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Close" }));

  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
});

it("should fail to show a log the factory does not have", async () => {
  renderInApp(<LogDialog slug="shell-completions" log="logs/gone.jsonl" onClose={() => undefined} />);

  expect(await screen.findByText("log 'logs/gone.jsonl' not found for task 'shell-completions'")).toBeInTheDocument();
});

it("should fail to show a log if the factory refuses", async () => {
  theFake().refuse("followLog", new Refusal("the log is too large to send"));
  renderInApp(<LogDialog slug="shell-completions" log="20261201T115800Z-building.jsonl" onClose={() => undefined} />);

  expect(await screen.findByText("the log is too large to send")).toBeInTheDocument();
});

function entriesOf(dialog: HTMLElement): (string | null)[] {
  return within(within(dialog).getByRole("list", { name: "Transcript" }))
    .getAllByRole("listitem")
    .map((item) => item.textContent);
}

/** Every line of a fake log, as following it gives them. */
function linesOf(slug: string, log: string): Promise<string[]> {
  const lines: string[] = [];
  return new Promise((resolve, reject) => {
    theFake().followLog("todo-cli", slug, log, {
      line: (text) => lines.push(text),
      end: () => resolve(lines),
      fail: (message) => reject(new Error(message)),
    });
  });
}

/** The dialog read the whole log of the session at work, and follows it. */
async function followed(slug: string, log: string): Promise<void> {
  await vi.waitFor(() => expect(theFake().following("todo-cli", slug, log)).toEqual(1));
}

/** `element` as a box `height` tall over `content` that can change, which
 * jsdom does not lay out. */
function scrollable(element: HTMLElement, size: { height: number; content: number }) {
  const view = { element, content: size.content };
  let top = 0;
  Object.defineProperty(element, "clientHeight", { configurable: true, get: () => size.height });
  Object.defineProperty(element, "scrollHeight", { configurable: true, get: () => view.content });
  Object.defineProperty(element, "scrollTop", {
    configurable: true,
    get: () => top,
    set: (value: number) => {
      top = value;
    },
  });
  return view;
}
