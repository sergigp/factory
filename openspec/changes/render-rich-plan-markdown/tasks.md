# Tasks

## 1. Walking skeleton

- [x] 1.1 Add `mermaid` and `remark-gfm` to `apps/desktop` (`npm install`, lockfile committed). Create every type and signature in design.md's ## Types & Signatures, in the files it names, with trivial bodies: `PlanMarkdown` (renders `<Markdown>` as today), `DiagramBlock` (shows the source in a `pre`), `DiagramDialog` (uses `Dialog`, shows nothing but its title), `diagramTitle` (returns `undefined`), `DiagramRenderer` / `mermaidConfig` / `createMermaidDiagramRenderer` / `diagramRenderer` (`draw` resolves `""`), and `test-support/fake-mermaid.ts` wired with `vi.mock("mermaid")` in `test-setup.ts`. `PlanViewer` renders `PlanMarkdown`. Done when `scripts/run-tests.sh --lint --web` passes with no new tests.

## 2. Behaviour (TDD)

- [x] 2.1 `it("should render a table in a plan file")`: `remark-gfm` in `PlanMarkdown`; CSS for tables (borders, horizontal scroll when wide).
- [x] 2.2 `it("should render task list items with checkboxes that cannot be changed")`.
- [x] 2.3 `it("should draw a mermaid block as a figure labelled by its title")`: `pre` override routes `language-mermaid` to `DiagramBlock`; the renderer parses and renders through the library; `diagramTitle` reads the frontmatter.
- [x] 2.4 `it("should label a diagram without a title as Diagram")`.
- [x] 2.5 `it("should keep a code block in another language as code")`.
- [x] 2.6 `it("should show a diagram's source while it is drawn")`.
- [x] 2.7 `it("should show the source and the reason when a diagram cannot be drawn")`: "This diagram could not be drawn: <reason>".
- [x] 2.8 `it("should draw the other diagrams of a file when one cannot be drawn")`: draws queued one at a time.
- [x] 2.9 `it("should show a diagram's source and the diagram again")`: "Show source" / "Show diagram".
- [x] 2.10 `it("should open a diagram at full size")`: "Full size" opens `DiagramDialog` at 100%.
- [x] 2.11 `it("should zoom a full-size diagram between 25% and 400%")`: zoom sets the SVG's width, the dialog body scrolls.
- [x] 2.12 `it("should draw diagrams with the strict security level")`: `mermaidConfig` with `securityLevel: "strict"`, `startOnLoad: false`, theme `base` from the CSS variables.
- [x] 2.13 `it("should not follow a link inside a diagram")`.
- [x] 2.14 `it("should not load the diagram library for a plan without diagrams")`.
- [x] 2.15 `it("should load the diagram library once for several diagrams")`.
- [x] 2.16 Add a mermaid block (after the `rust` block, so existing `pre code` queries still find it first) and a table to the fake's sample plan (`fake-seed.ts` `dueDatesPlan` design.md); verify `npm run dev:fake` shows them and `npm --prefix apps/desktop test` passes.

## 3. Infrastructure adapters (TDD)

Real `mermaid` in Chromium. The fake agent (`e2e-tests/fakes/agent.mjs`) gets a planning action `rich-plan`: the `plan` action's proposal plus a GFM table, a titled flowchart, a broken diagram, a node labelled `<img src=x onerror=...>` and a `click … href` node. New spec `e2e-tests/tests/plan-viewer.spec.js`, with a row in `docs/testing.md`'s spec table.

- [x] 3.1 `test("a plan's table and diagrams are drawn, and a broken diagram shows its source")`.
- [ ] 3.2 `test("a diagram cannot run a script or navigate")`.
- [x] 3.3 `test("the board does not load the diagram library")`.

## 4. Verification

- [x] 4.1 `scripts/run-tests.sh --lint --rust --web --web-ui` passes.
- [x] 4.2 `scripts/run-tests.sh --e2e` passes.
- [x] 4.3 Bundle: `npm run build` in `apps/desktop` on `main` and on this branch; the entry chunk (`assets/index-*.js`) contains no mermaid code and grows by no more than `remark-gfm`'s size; record both `dist/` sizes and the entry chunk's size for the PR. Measured: entry chunk 417.9 kB → 471.4 kB (gzip 125.9 → 142.0 kB), no mermaid code in it; remark-gfm alone is 52.0 kB (gzip 16.4 kB), the rest is the new components; `dist/` 0.43 MB → 5.85 MB, all of it lazy chunks (`mermaid.core` 670 kB, `elk` 1.5 MB, one per diagram type).
- [ ] 4.4 Manual (agent): `factory serve --listen 127.0.0.1:<free port>` built with `--features web-ui`, `FACTORY_HOME` in a temp dir, a project whose plan file has the screenshot's flowchart (`classDef new/changed/removed`, subgraphs, frontmatter title) and a table; with the Playwright MCP browser open the task's plan and screenshot: the diagram drawn with its colours and subgraphs and scaled to the column, the table, "Show source", "Full size" with zoom; no console errors. Stop the server and delete the temp `FACTORY_HOME`.
- [ ] 4.5 Manual (human): in the Tauri window (`scripts/run-desktop.sh`), open a plan with diagrams: they draw under the app's CSP (no CSP errors in the devtools console), "Full size" opens and scrolls, a click on a diagram's link does not navigate the window; judge that the diagram's look matches the app.
