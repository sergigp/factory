import { screen, waitFor, within } from "@testing-library/react";
import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import { boardProject, theFake } from "../test-support/fake-board";
import { renderApp } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { CancelledDialog } from "./CancelledDialog";

it("should list the cancelled tasks of the project", async () => {
  const user = await renderApp();

  await user.click(screen.getByRole("button", { name: "2 cancelled" }));
  const dialog = screen.getByRole("dialog", { name: "Cancelled tasks" });

  expect(dialog).toHaveTextContent("In todo-cli");
  expect(within(dialog).getAllByRole("listitem").map((row) => row.querySelector(".mono")?.textContent)).toEqual([
    expect.stringMatching(/^remote-sync · cancelled \d+ \w+$/),
    expect.stringMatching(/^interactive-mode · cancelled \d+ \w+$/),
  ]);
});

it("should list a cancelled task by its title", async () => {
  theFake().setTitle("todo-cli", "remote-sync", "Remote sync");
  const user = await renderApp();

  await user.click(screen.getByRole("button", { name: "2 cancelled" }));
  const dialog = screen.getByRole("dialog", { name: "Cancelled tasks" });

  expect(within(dialog).getAllByRole("listitem").map((row) => row.querySelector(".strong")?.textContent)).toEqual([
    "Remote sync",
    "An interactive mode with arrow keys.",
  ]);
});

it("should open the history of a cancelled task", async () => {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "2 cancelled" }));

  await user.click(within(screen.getByRole("dialog")).getAllByRole("button", { name: "History" })[0]!);

  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  expect(await screen.findByTitle("Sync todos with a remote server.")).toBeInTheDocument();
  expect(screen.getByRole("heading", { level: 1, name: "Cancelled" })).toBeInTheDocument();
  expect(screen.getByText("You cancelled the task.")).toBeInTheDocument();
});

it("should remove the record of a cancelled task", async () => {
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "2 cancelled" }));
  const dialog = screen.getByRole("dialog", { name: "Cancelled tasks" });

  await user.click(within(dialog).getAllByRole("button", { name: "Remove record" })[0]!);

  await waitFor(() => expect(within(dialog).getAllByRole("listitem")).toHaveLength(1));
  expect((await boardProject("todo-cli")).tasks.map((task) => task.slug)).not.toContain("remote-sync");
});

it("should fail to remove a record if the factory refuses, in the dialog", async () => {
  theFake().refuse("remove", new Refusal("the task is locked by another command"));
  const user = await renderApp();
  await user.click(screen.getByRole("button", { name: "2 cancelled" }));
  const dialog = screen.getByRole("dialog", { name: "Cancelled tasks" });

  await user.click(within(dialog).getAllByRole("button", { name: "Remove record" })[0]!);

  expect(await within(dialog).findByRole("alert")).toHaveTextContent("the task is locked by another command");
  expect(within(dialog).getAllByRole("listitem")).toHaveLength(2);
});

it("should say there is none", () => {
  renderInApp(<CancelledDialog tasks={[]} onClose={() => undefined} />);

  expect(screen.getByRole("dialog", { name: "Cancelled tasks" })).toHaveTextContent("No cancelled tasks.");
});
