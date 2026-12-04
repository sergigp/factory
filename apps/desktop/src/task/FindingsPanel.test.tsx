import { screen, within } from "@testing-library/react";
import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import { boardTask, theFake } from "../test-support/fake-board";
import { openTask, renderApp } from "../test-support/render-app";

const PRIORITY = "Give each todo a priority and sort by it.";

it("should show the findings to decide, with the recommendations chosen", async () => {
  const user = await renderApp();

  await openTask(user, PRIORITY);

  expect(screen.getByRole("heading", { level: 1, name: "2 findings need your decision" })).toBeInTheDocument();
  expect(decisions()).toEqual([
    ["F2 · Two todos with the same priority change order between runs", "Fix it · recommended"],
    ["F4 · The flag is --priority, the plan says --prio", "The code is right, change the plan · recommended"],
  ]);
  expect(within(finding("F2")).getByText(/^At stake:/).closest("p")).toHaveTextContent(
    "At stake: Left as it is, the list looks shuffled each time. Fixing it adds a second sort key, which the plan does not mention.",
  );
  expect(screen.getByRole("button", { name: "Send decisions, plan again" })).toBeInTheDocument();
  expect(screen.getByText("A plan change sends the task back to Planning.")).toBeInTheDocument();
});

it("should show the findings already settled", async () => {
  const user = await renderApp();

  await openTask(user, PRIORITY);

  const settled = screen.getByRole("heading", { name: "Already settled · 3" }).closest("section");
  expect(within(settled!).getAllByRole("row").slice(1).map((row) => row.textContent)).toEqual([
    "F1MediumTeststests/sort.rs:8No test for an empty listFixed",
    "F3LowConventionssrc/todo.rs:12Public field should be a methodFixed",
    "F5LowConventionssrc/cli/list.rs:30Magic number for column widthLeft",
  ]);
});

it("should send the decisions and resume verification", async () => {
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await user.click(within(finding("F4")).getByRole("radio", { name: "Leave it" }));
  await user.type(screen.getByLabelText("Anything else for the agent? (optional)"), "Sort by id second");
  await user.click(screen.getByRole("button", { name: "Send decisions, resume verification" }));

  expect(await screen.findByText("Decisions sent. An agent resumed verification.")).toHaveRole("status");
  const detail = await theFake().task("todo-cli", "priority-levels");
  expect(detail.findings.map((each) => `${each.id}=${each.status}`)).toEqual(["F1=fixed", "F2=to-fix", "F3=fixed", "F4=left", "F5=left"]);
  expect([detail.task.phase, detail.task.agent_running, [...detail.history].reverse().find((entry) => entry.event === "answered")?.note]).toEqual([
    "verification",
    true,
    "F2=fix, F4=leave; Sort by id second",
  ]);
});

it("should send the task back to planning if the plan must change", async () => {
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await user.click(screen.getByRole("button", { name: "Send decisions, plan again" }));

  expect(await screen.findByText("Decisions sent. The task is back in Planning.")).toHaveRole("status");
  expect((await boardTask("priority-levels")).phase).toEqual("planning");
});

it("should fail to send the decisions if the factory refuses, and stay on them", async () => {
  theFake().refuse("answer", new Refusal("task is not blocked"));
  const user = await renderApp();
  await openTask(user, PRIORITY);

  await user.click(screen.getByRole("button", { name: "Send decisions, plan again" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("task is not blocked");
  expect(screen.getByRole("button", { name: "Send decisions, plan again" })).toBeEnabled();
  expect((await boardTask("priority-levels")).findings_awaiting_decision).toEqual(2);
});

function finding(id: string): HTMLElement {
  return screen.getAllByRole("group").find((group) => group.querySelector("legend")?.textContent?.startsWith(id)) ?? document.body;
}

function decisions(): [string, string][] {
  return screen
    .getAllByRole("group")
    .map((group) => [
      group.querySelector("legend")?.textContent ?? "",
      within(group).getByRole("radio", { checked: true }).closest("label")?.textContent ?? "",
    ]);
}
