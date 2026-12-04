import { screen, within } from "@testing-library/react";
import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import { theFake } from "../test-support/fake-board";
import { openTask, renderApp } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { LogDialog } from "./LogDialog";

it("should show the transcript of a session log", async () => {
  const user = await renderApp();
  await openTask(user, "Generate shell completions for bash, zsh and fish.");

  await user.click(screen.getAllByRole("button", { name: "Open log" })[0]!);
  const dialog = screen.getByRole("dialog", { name: "Agent session" });

  expect(dialog).toHaveTextContent("logs/20261201T115800-building.jsonl");
  expect(within(dialog).getByText("Loading…")).toBeInTheDocument();
  expect(await within(dialog).findByText("1m 15s · 3 turns · $0.42")).toBeInTheDocument();
  expect(entriesOf(dialog)).toEqual([
    "Building: reading the plan.",
    "Read openspec/changes/shell-completions/tasks.md",
    "Bash cargo test",
    "The tests pass.",
  ]);
  expect(within(dialog).queryByText("Loading…")).not.toBeInTheDocument();
});

it("should close", async () => {
  const user = await renderApp();
  await openTask(user, "Generate shell completions for bash, zsh and fish.");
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
  renderInApp(<LogDialog slug="shell-completions" log="logs/20261201T115800-building.jsonl" onClose={() => undefined} />);

  expect(await screen.findByText("the log is too large to send")).toBeInTheDocument();
});

function entriesOf(dialog: HTMLElement): (string | null)[] {
  return within(within(dialog).getByRole("list", { name: "Transcript" }))
    .getAllByRole("listitem")
    .map((item) => item.textContent);
}
