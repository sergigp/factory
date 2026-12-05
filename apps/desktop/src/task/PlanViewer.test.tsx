import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { expect, it } from "vitest";
import type { PlanFile } from "../api/factory";
import { saveSettings } from "../api/settings";
import { createMermaidDiagramRenderer, DiagramRendererContext, type DiagramRenderer } from "../app/mermaid-diagram-renderer";
import { boardTask, theFake } from "../test-support/fake-board";
import { fakeMermaid } from "../test-support/fake-mermaid";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { renderInApp } from "../test-support/render-in-app";
import { PlanViewer } from "./PlanViewer";

const MODULES_TOUCHED = "```mermaid\n---\ntitle: Modules touched\n---\nflowchart LR\n  domain --> server\n```\n";
const BROKEN = "```mermaid\nflowchat LR\n  a --> b\n```\n";

it("should show the plan's first file, with a tab for each", async () => {
  await renderPlan();

  expect(screen.getAllByRole("tab").map((tab) => [tab.textContent, tab.getAttribute("aria-selected")])).toEqual([
    ["proposal.md", "true"],
    ["design.md", "false"],
    ["tasks.md · 0/7", "false"],
    ["specs/todo-add/spec.md", "false"],
  ]);
  expect(screen.getByText("openspec/changes/add-due-dates/proposal.md")).toBeInTheDocument();
  expect(screen.getByRole("tabpanel")).toContainElement(screen.getByRole("heading", { level: 2, name: "Why" }));
});

it("should list the plan's files in reading order", async () => {
  await renderFiles(["design.md", "proposal.md", "specs/b/spec.md", "specs/a/spec.md", "tasks.md"].map((name) => file(name, `# ${name}\n`)));

  expect(tabs()).toEqual([
    ["proposal.md", "true"],
    ["design.md", "false"],
    ["tasks.md", "false"],
    ["specs/a/spec.md", "false"],
    ["specs/b/spec.md", "false"],
  ]);
});

it("should start on the task list if the plan has no proposal", async () => {
  await renderFiles([file("notes.md", "# Notes\n"), file("tasks.md", "# Tasks\n")]);

  expect(tabs()).toEqual([
    ["tasks.md", "true"],
    ["notes.md", "false"],
  ]);
});

it("should show the task list's progress in its tab", async () => {
  const boxes = ["x", "x", "x", " ", " ", " ", " ", " "].map((mark, place) => `- [${mark}] task ${place + 1}`).join("\n");
  await renderFiles([file("proposal.md", "# Why\n"), file("tasks.md", `## Tasks\n\n${boxes}\n`)]);

  expect(tabs()).toEqual([
    ["proposal.md", "true"],
    ["tasks.md · 3/8", "false"],
  ]);
});

it("should keep the file chosen when the plan is read again", async () => {
  const user = userEvent.setup();
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const before = [file("proposal.md", "# Why\n"), file("tasks.md", "- [ ] write it\n")];
  const after = [file("proposal.md", "# Why\n"), file("tasks.md", "- [x] write it\n- [ ] test it\n")];
  let readAgain = () => {};
  function ReadAgain() {
    const [files, setFiles] = useState(before);
    readAgain = () => setFiles(after);
    return <PlanViewer task={detail.task} files={files} />;
  }
  renderInApp(<ReadAgain />);

  await user.click(screen.getByRole("tab", { name: "tasks.md · 0/1" }));
  act(() => readAgain());

  expect([tabs(), screen.getAllByRole("checkbox").map((box) => (box as HTMLInputElement).checked)]).toEqual([
    [
      ["proposal.md", "false"],
      ["tasks.md · 1/2", "true"],
    ],
    [true, false],
  ]);
});

it("should show the file of the tab chosen, as markdown", async () => {
  const user = userEvent.setup();
  await renderPlan();

  await user.click(screen.getByRole("tab", { name: "design.md" }));

  expect(screen.getByRole("tab", { name: "design.md" })).toHaveAttribute("aria-selected", "true");
  expect(screen.getByRole("heading", { level: 2, name: "Types & Signatures" })).toBeInTheDocument();
  expect(screen.getByRole("tabpanel").querySelector("pre code")).toHaveTextContent("pub struct DueDate(NaiveDate);");
});

it("should open the file shown in VS Code", async () => {
  const window = fakeDesktopWindow();
  const user = userEvent.setup();
  await renderPlan();

  await user.click(screen.getByRole("tab", { name: "tasks.md · 0/7" }));
  await user.click(screen.getByRole("button", { name: "Open in VS Code" }));

  await waitFor(() =>
    expect(window.opened).toEqual(["vscode://file/~/.factory/worktrees/add-due-dates/openspec/changes/add-due-dates/tasks.md"]),
  );
});

it("should open the file over SSH if the server's host is set", async () => {
  saveSettings({ serverAddress: null, sshHost: "lab" });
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

it("should say a task has no plan files yet", async () => {
  renderInApp(<PlanViewer task={await boardTask("archive-done-todos")} files={[]} />);

  expect(screen.getByText("This task has no plan files yet.")).toBeInTheDocument();
});

it("should show a file that is not markdown as it is", async () => {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const yaml = "schema: spec-driven\ncreated: 2026-12-04\n";
  renderInApp(<PlanViewer task={detail.task} files={[{ path: "openspec/changes/add-due-dates/.openspec.yaml", markdown: yaml }]} />);

  expect(screen.getByRole("tabpanel").querySelector("pre code")?.textContent).toBe(yaml);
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
  expect(screen.getByRole("tabpanel").querySelector("pre code.language-rust")).toHaveTextContent("pub fn apply() {}");
  expect(screen.getAllByRole("figure")).toHaveLength(1);
});

it("should show a diagram's source while it is drawn", async () => {
  await renderMarkdown(MODULES_TOUCHED);

  expect(screen.getByRole("tabpanel").querySelector("pre code.language-mermaid")).toHaveTextContent("flowchart LR domain --> server");
  expect(await screen.findByRole("figure", { name: "Modules touched" })).toBeInTheDocument();
});

it("should show the source and the reason when a diagram cannot be drawn", async () => {
  await renderMarkdown(BROKEN);

  expect(await screen.findByText("This diagram could not be drawn: Parse error: no diagram type detected for: flowchat LR")).toBeInTheDocument();
  expect(screen.getByRole("tabpanel").querySelector("pre code.language-mermaid")).toHaveTextContent("flowchat LR a --> b");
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
  await renderMarkdown(MODULES_TOUCHED, createMermaidDiagramRenderer(() => import("mermaid")));

  await screen.findByRole("figure", { name: "Modules touched" });
  expect(fakeMermaid.config).toMatchObject({
    startOnLoad: false,
    securityLevel: "strict",
    theme: "base",
    themeVariables: { primaryTextColor: "#111111", primaryBorderColor: "#222222" },
  });
  document.documentElement.removeAttribute("style");
});

it("should not follow a link inside a diagram", async () => {
  const user = userEvent.setup();
  const linked: DiagramRenderer = { draw: async () => '<svg><a href="https://example.com"><text>domain</text></a></svg>' };
  await renderMarkdown(MODULES_TOUCHED, linked);
  const figure = await screen.findByRole("figure", { name: "Modules touched" });

  const inBlock = fireEvent.click(within(figure).getByText("domain"));
  await user.click(within(figure).getByRole("button", { name: "Full size" }));
  const inDialog = fireEvent.click(within(screen.getByRole("dialog", { name: "Modules touched" })).getByText("domain"));

  expect({ inBlock, inDialog }).toEqual({ inBlock: false, inDialog: false });
});

it("should not load the diagram library for a plan without diagrams", async () => {
  await renderMarkdown("```rust\npub fn apply() {}\n```\n", createMermaidDiagramRenderer(() => import("mermaid")));

  await waitFor(() => expect(screen.getByRole("tabpanel").querySelector("pre code")).toBeInTheDocument());
  expect(fakeMermaid.initializations).toBe(0);
});

it("should load the diagram library once for several diagrams", async () => {
  await renderMarkdown(MODULES_TOUCHED + "\n```mermaid\nsequenceDiagram\n  app ->> server: GET\n```\n", createMermaidDiagramRenderer(() => import("mermaid")));

  expect(await screen.findByRole("figure", { name: "Modules touched" })).toBeInTheDocument();
  expect(await screen.findByRole("figure", { name: "Diagram" })).toBeInTheDocument();
  expect(fakeMermaid.initializations).toBe(1);
});

async function renderPlan() {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  return renderInApp(<PlanViewer task={detail.task} files={detail.plan_files} />);
}

async function renderFiles(files: PlanFile[]) {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  return renderInApp(<PlanViewer task={detail.task} files={files} />);
}

/** A file of the plan of add-due-dates, by its path in the plan folder. */
function file(name: string, markdown: string): PlanFile {
  return { path: `openspec/changes/add-due-dates/${name}`, markdown };
}

/** Each tab's label and whether it is selected. */
function tabs(): [string | null, string | null][] {
  return screen.getAllByRole("tab").map((tab) => [tab.textContent, tab.getAttribute("aria-selected")]);
}

async function renderMarkdown(markdown: string, renderer?: DiagramRenderer) {
  const detail = await theFake().task("todo-cli", "add-due-dates");
  const viewer = <PlanViewer task={detail.task} files={[{ path: "openspec/changes/add-due-dates/design.md", markdown }]} />;
  return renderInApp(renderer ? <DiagramRendererContext value={renderer}>{viewer}</DiagramRendererContext> : viewer);
}
