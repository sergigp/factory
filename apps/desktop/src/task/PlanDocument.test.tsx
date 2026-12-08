import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { beforeEach, expect, it } from "vitest";
import type { PlanFile, Task } from "../api/factory";
import type { FakeTask } from "../api/fake-task";
import { saveSettings } from "../api/settings";
import { DiagramRendererContext, type DiagramRenderer } from "../app/mermaid-diagram-renderer";
import { TEST_NOW, startNewFake, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { createFakeMermaid, fakeDiagramRenderer } from "../test-support/fake-mermaid";
import { aFakeProject } from "../test-support/fake-project-builder";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { aFakeTask } from "../test-support/fake-task-builder";
import { renderInApp } from "../test-support/render-in-app";
import { PlanDocument } from "./PlanDocument";

const MODULES_TOUCHED = "```mermaid\n---\ntitle: Modules touched\n---\nflowchart LR\n  domain --> server\n```\n";
const BROKEN = "```mermaid\nflowchat LR\n  a --> b\n```\n";

beforeEach(() => {
  startNewFake({ projects: [aFakeProject([aPlannedTask()])], clock: fakeClock(TEST_NOW) });
});

it("should render the proposal and design", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");

  const proposal = renderInApp(<Plan task={detail.task} files={[detail.plan_files[0]!]} />);
  const first = [screen.getByRole("heading", { level: 2, name: "proposal.md" }), screen.getByRole("heading", { level: 2, name: "Why" })].length;
  proposal.unmount();
  renderInApp(<Plan task={detail.task} files={[detail.plan_files[1]!]} />);

  expect([first, screen.getByRole("heading", { level: 2, name: "Approach" }).textContent, screen.queryByRole("group", { name: "Plan files" })]).toEqual([2, "Approach", null]);
});

it("should choose among the spec files and keep the choice", async () => {
  const user = userEvent.setup();
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const specs = [file("specs/a/spec.md", "# Alpha"), file("specs/b/spec.md", "# Beta")];
  const shown = renderInApp(<Plan task={detail.task} files={specs} />);
  const pressed = () => within(screen.getByRole("group", { name: "Plan files" })).getAllByRole("button").map((button) => [button.textContent, button.getAttribute("aria-pressed")]);
  const before = pressed();

  await user.click(screen.getByRole("button", { name: "specs/b/spec.md" }));
  shown.rerender(<Plan task={detail.task} files={specs.map((spec) => ({ ...spec }))} />);

  expect([before, pressed(), screen.getByRole("heading", { level: 1 }).textContent]).toEqual([
    [
      ["specs/a/spec.md", "true"],
      ["specs/b/spec.md", "false"],
    ],
    [
      ["specs/a/spec.md", "false"],
      ["specs/b/spec.md", "true"],
    ],
    "Beta",
  ]);
});

it("should open the shown file in vs code", async () => {
  const window = fakeDesktopWindow();
  await renderPlan();

  await userEvent.click(screen.getByRole("button", { name: "Open in VS Code" }));

  await waitFor(() => expect(window.opened).toEqual([expect.stringContaining("openspec/changes/add-due-dates/proposal.md")]));
});

it("should open the file over SSH if the server's host is set", async () => {
  saveSettings({ serverAddress: undefined, sshHost: "lab" });
  const window = fakeDesktopWindow();
  const user = userEvent.setup();
  await renderPlan();

  await user.click(screen.getByRole("button", { name: "Open in VS Code" }));

  await waitFor(() =>
    expect(window.opened).toEqual([
      "vscode://vscode-remote/ssh-remote+lab/~/.factory/worktrees/add-due-dates/openspec/changes/add-due-dates/proposal.md",
    ]),
  );
});

it("should say if the system fails to open the file", async () => {
  fakeDesktopWindow(new Error("no application handles vscode: links"));
  const user = userEvent.setup();
  const { asked } = await renderPlan();

  await user.click(screen.getByRole("button", { name: "Open in VS Code" }));

  await waitFor(() => expect(asked.notices).toEqual(["no application handles vscode: links"]));
});

it("should show a file that is not markdown as it is", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const yaml = "schema: spec-driven\ncreated: 2026-12-04\n";
  renderInApp(<Plan task={detail.task} files={[{ path: "openspec/changes/add-due-dates/.openspec.yaml", markdown: yaml }]} />);

  expect(rendered().querySelector("pre code")?.textContent).toBe(yaml);
});

it("should render a table in a plan file", async () => {
  await renderMarkdown("| Module | Change |\n| --- | --- |\n| domain | new |\n| server | changed |\n");

  const table = screen.getByRole("table");
  expect(within(table).getAllByRole("row").map((row) => row.textContent)).toEqual(["ModuleChange", "domainnew", "serverchanged"]);
  expect(within(table).getAllByRole("columnheader").map((cell) => cell.textContent)).toEqual(["Module", "Change"]);
});

it("should render task list items with checkboxes that cannot be changed", async () => {
  await renderMarkdown("- [x] done\n- [ ] to do\n");

  expect(screen.getAllByRole("checkbox").map((box) => [(box as HTMLInputElement).checked, (box as HTMLInputElement).disabled])).toEqual([
    [true, true],
    [false, true],
  ]);
});

it("should draw a mermaid block as a figure labelled by its title", async () => {
  await renderMarkdown(MODULES_TOUCHED);

  const figure = await screen.findByRole("figure", { name: "Modules touched" });
  expect(figure.querySelector("svg")).toHaveAttribute("data-source", "flowchart LR\n  domain --> server");
  expect(screen.queryByText(/flowchart LR/)).not.toBeInTheDocument();
});

it("should label a diagram without a title as Diagram", async () => {
  await renderMarkdown("```mermaid\nflowchart LR\n  a --> b\n```\n");

  expect(await screen.findByRole("figure", { name: "Diagram" })).toContainElement(document.querySelector("svg"));
});

it("should keep a code block in another language as code", async () => {
  await renderMarkdown("```rust\npub fn apply() {}\n```\n\n" + MODULES_TOUCHED);

  await screen.findByRole("figure", { name: "Modules touched" });
  expect(rendered().querySelector("pre code.language-rust")).toHaveTextContent("pub fn apply() {}");
  expect(screen.getAllByRole("figure")).toHaveLength(1);
});

it("should show a diagram's source while it is drawn", async () => {
  await renderMarkdown(MODULES_TOUCHED);

  expect(rendered().querySelector("pre code.language-mermaid")).toHaveTextContent("flowchart LR domain --> server");
  expect(await screen.findByRole("figure", { name: "Modules touched" })).toBeInTheDocument();
});

it("should show the source and the reason when a diagram cannot be drawn", async () => {
  await renderMarkdown(BROKEN);

  expect(await screen.findByText("This diagram could not be drawn: Parse error: no diagram type detected for: flowchat LR")).toBeInTheDocument();
  expect(rendered().querySelector("pre code.language-mermaid")).toHaveTextContent("flowchat LR a --> b");
  expect(screen.queryByRole("figure")).not.toBeInTheDocument();
});

it("should draw the other diagrams of a file when one cannot be drawn", async () => {
  await renderMarkdown(BROKEN + "\n" + MODULES_TOUCHED + "\n```mermaid\nsequenceDiagram\n  app ->> server: GET\n```\n");

  expect(await screen.findByText(/^This diagram could not be drawn:/)).toBeInTheDocument();
  expect(await screen.findByRole("figure", { name: "Modules touched" })).toBeInTheDocument();
  expect(await screen.findByRole("figure", { name: "Diagram" })).toBeInTheDocument();
});

it("should show a diagram's source and the diagram again", async () => {
  const user = userEvent.setup();
  await renderMarkdown(MODULES_TOUCHED);
  const figure = await screen.findByRole("figure", { name: "Modules touched" });

  await user.click(within(figure).getByRole("button", { name: "Show source" }));

  expect(figure.querySelector("svg")).toBeNull();
  expect(figure.querySelector("pre code")).toHaveTextContent("title: Modules touched --- flowchart LR domain --> server");
  await user.click(within(figure).getByRole("button", { name: "Show diagram" }));
  expect(figure.querySelector("pre")).toBeNull();
  expect(figure.querySelector("svg")).not.toBeNull();
});

it("should open a diagram at full size", async () => {
  const user = userEvent.setup();
  await renderMarkdown(MODULES_TOUCHED);
  const figure = await screen.findByRole("figure", { name: "Modules touched" });

  await user.click(within(figure).getByRole("button", { name: "Full size" }));

  const dialog = screen.getByRole("dialog", { name: "Modules touched" });
  expect(dialog.querySelector("svg")).toHaveAttribute("data-source", "flowchart LR\n  domain --> server");
  expect(within(dialog).getByText("100%")).toBeInTheDocument();
});

it("should draw diagrams with the strict security level", async () => {
  document.documentElement.style.setProperty("--text", "#111111");
  document.documentElement.style.setProperty("--border-strong", "#222222");
  document.documentElement.style.setProperty("font-family", "Inter");
  const mermaid = createFakeMermaid();
  await renderMarkdown(MODULES_TOUCHED, fakeDiagramRenderer(mermaid));

  await screen.findByRole("figure", { name: "Modules touched" });
  expect(mermaid.config).toEqual({
    startOnLoad: false,
    securityLevel: "strict",
    htmlLabels: false,
    theme: "base",
    fontFamily: "Inter",
    themeVariables: { fontSize: "13px", primaryTextColor: "#111111", textColor: "#111111", primaryBorderColor: "#222222" },
  });
  document.documentElement.removeAttribute("style");
});

it("should not follow a link inside a diagram", async () => {
  const user = userEvent.setup();
  const linked: DiagramRenderer = { draw: () => Promise.resolve('<svg><a href="https://example.com"><text>domain</text></a></svg>') };
  await renderMarkdown(MODULES_TOUCHED, linked);
  const figure = await screen.findByRole("figure", { name: "Modules touched" });

  const inBlock = fireEvent.click(within(figure).getByText("domain"));
  await user.click(within(figure).getByRole("button", { name: "Full size" }));
  const inDialog = fireEvent.click(within(screen.getByRole("dialog", { name: "Modules touched" })).getByText("domain"));

  expect({ inBlock, inDialog }).toEqual({ inBlock: false, inDialog: false });
});

it("should not load the diagram library for a plan without diagrams", async () => {
  const mermaid = createFakeMermaid();
  await renderMarkdown("```rust\npub fn apply() {}\n```\n", fakeDiagramRenderer(mermaid));

  await waitFor(() => expect(rendered().querySelector("pre code")).toBeInTheDocument());
  expect(mermaid.initializations).toBe(0);
});

it("should load the diagram library once for several diagrams", async () => {
  const mermaid = createFakeMermaid();
  await renderMarkdown(MODULES_TOUCHED + "\n```mermaid\nsequenceDiagram\n  app ->> server: GET\n```\n", fakeDiagramRenderer(mermaid));

  expect(await screen.findByRole("figure", { name: "Modules touched" })).toBeInTheDocument();
  expect(await screen.findByRole("figure", { name: "Diagram" })).toBeInTheDocument();
  expect(mermaid.initializations).toBe(1);
});

/** A task planned in its worktree: a proposal and a design. */
function aPlannedTask(): FakeTask {
  return aFakeTask(
    { slug: "add-due-dates", phase: "ready-to-build", plan: "openspec/changes/add-due-dates", worktree: "~/.factory/worktrees/add-due-dates" },
    {
      asked: true,
      plan_files: [
        file("proposal.md", "## Why\n\nTodos have no notion of time.\n"),
        file("design.md", "## Approach\n\nThe due date is an optional value object on the todo.\n"),
      ],
    },
  );
}

async function renderPlan() {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  return renderInApp(<Plan task={detail.task} files={[detail.plan_files[0]!]} />);
}

/** A file of the plan of add-due-dates, by its path in the plan folder. */
function file(name: string, markdown: string): PlanFile {
  return { path: `openspec/changes/add-due-dates/${name}`, markdown };
}

/** Each tab's label and whether it is selected. */
async function renderMarkdown(markdown: string, renderer?: DiagramRenderer) {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const viewer = <Plan task={detail.task} files={[{ path: "openspec/changes/add-due-dates/design.md", markdown }]} />;
  return renderInApp(renderer ? <DiagramRendererContext value={renderer}>{viewer}</DiagramRendererContext> : viewer);
}

/** The document with its spec file chosen, as the task screen holds it. */
function Plan({ task, files }: { task: Task; files: PlanFile[] }) {
  const [chosen, setChosen] = useState<string>();
  return <PlanDocument task={task} files={files} chosen={chosen} onChoose={setChosen} />;
}

function rendered(): HTMLElement {
  return document.querySelector<HTMLElement>(".markdown")!;
}
