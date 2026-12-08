import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import type { ProjectBoard } from "../api/factory";
import { READY } from "../test-support/fake-board";
import { aTask } from "../test-support/task-builder";
import { ProjectMenu } from "./ProjectMenu";

it("should show the current project, closed", () => {
  render(<ProjectMenu scheduler={undefined} projects={allProjects()} current="todo-cli" onSelect={() => undefined} />);

  expect(screen.getByRole("button", { name: "todo-cli" })).toHaveAttribute("aria-expanded", "false");
  expect(screen.queryByRole("menu")).not.toBeInTheDocument();
});

it("should show the project's first letter before its name", () => {
  const factory: ProjectBoard = { name: "factory", repository: "~/factory", tasks: [], error: undefined, readiness: READY };
  render(<ProjectMenu scheduler={undefined} projects={[factory]} current="factory" onSelect={() => undefined} />);

  const button = screen.getByRole("button", { name: /^factory/ });

  expect(button.textContent).toBe("ffactory▾");
});

it("should list every project with how much waits there", async () => {
  const quiet: ProjectBoard = { name: "quiet", repository: "~/quiet", tasks: [aTask({ slug: "export", phase: "building", waits_on: "agent", agent_running: true })], error: undefined, readiness: READY };
  render(<ProjectMenu scheduler={undefined} projects={[...allProjects(), quiet]} current="todo-cli" onSelect={() => undefined} />);

  await userEvent.click(screen.getByRole("button", { name: "todo-cli" }));

  expect(
    screen.getAllByRole("menuitemradio").map((item) => [item.textContent, item.getAttribute("aria-checked")]),
  ).toEqual([
    ["todo-cli2 waiting on you", "true"],
    ["yarrtube1 waiting on you", "false"],
    ["dotfilesNo open tasks", "false"],
    ["quiet1 open task", "false"],
  ]);
});

it("should select a project and close", async () => {
  const chosen: string[] = [];
  render(<ProjectMenu scheduler={undefined} projects={allProjects()} current="todo-cli" onSelect={(name) => chosen.push(name)} />);

  await userEvent.click(screen.getByRole("button", { name: "todo-cli" }));
  await userEvent.click(screen.getByRole("menuitemradio", { name: /yarrtube/ }));

  expect(chosen).toEqual(["yarrtube"]);
  expect(screen.queryByRole("menu")).not.toBeInTheDocument();
});

it("should close on Escape", async () => {
  render(<ProjectMenu scheduler={undefined} projects={allProjects()} current="todo-cli" onSelect={() => undefined} />);

  await userEvent.click(screen.getByRole("button", { name: "todo-cli" }));
  await userEvent.keyboard("{Escape}");

  expect(screen.queryByRole("menu")).not.toBeInTheDocument();
});

it("should close on a click outside it", async () => {
  render(
    <>
      <p>Outside</p>
      <ProjectMenu scheduler={undefined} projects={allProjects()} current="todo-cli" onSelect={() => undefined} />
    </>,
  );

  await userEvent.click(screen.getByRole("button", { name: "todo-cli" }));
  await userEvent.click(screen.getByText("Outside"));

  expect(screen.queryByRole("menu")).not.toBeInTheDocument();
});

it("should stay open on a click inside it", async () => {
  render(<ProjectMenu scheduler={undefined} projects={allProjects()} current="todo-cli" onSelect={() => undefined} />);

  await userEvent.click(screen.getByRole("button", { name: "todo-cli" }));
  await userEvent.pointer({ keys: "[MouseLeft>]", target: screen.getByRole("menu") });

  expect(screen.getByRole("menu")).toBeInTheDocument();
});

it("should close when its button is clicked again", async () => {
  render(<ProjectMenu scheduler={undefined} projects={allProjects()} current="todo-cli" onSelect={() => undefined} />);

  await userEvent.click(screen.getByRole("button", { name: "todo-cli" }));
  await userEvent.click(screen.getByRole("button", { name: "todo-cli" }));

  expect(screen.queryByRole("menu")).not.toBeInTheDocument();
});

function allProjects(): ProjectBoard[] {
  return [
    aProject("todo-cli", [aWaitingTask("one"), aWaitingTask("two")]),
    aProject("yarrtube", [aWaitingTask("three")]),
    aProject("dotfiles", []),
  ];
}

function aWaitingTask(slug: string): ProjectBoard["tasks"][number] {
  return aTask({ slug, phase: "planning", blocked: "2 open questions", open_questions: 2 });
}

function aProject(name: string, tasks: ProjectBoard["tasks"]): ProjectBoard {
  return { name, repository: `~/${name}`, tasks, error: undefined, readiness: READY };
}
