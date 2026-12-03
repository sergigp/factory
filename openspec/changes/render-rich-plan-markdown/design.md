# Design

## Review

- Drawn in the browser with `mermaid` loaded by `import("mermaid")` on first use, not on the server: the server stays a Rust binary with no Node/Chrome, and the fake and `dev:fake` get diagrams too.
- `securityLevel: "strict"`, not `sandbox` (an iframe fights the CSP and sizing) nor `loose`; the block also cancels clicks on links inside a diagram, since a link would navigate the Tauri window.
- Labels drawn as SVG text (`htmlLabels: false`), not HTML: under `strict`, mermaid 12 still lets a sanitised `<img>` from a label into the page; as SVG text the markup shows as (sanitised) text. Side effect: long labels wrap at a fixed width, sometimes mid-word.
- `mermaid.parse` before `mermaid.render`, renders queued one at a time: a failed render leaves stray nodes in `<body>` and `render` is not re-entrant.
- Theme `base` with `themeVariables` read from the app's CSS variables, not mermaid's `default` theme; light only.
- Full size is a dialog the block opens itself, not a `DialogRequest`: the SVG is the block's state, not something App can rebuild. Zoom sets the SVG's width (scrolls), not a CSS `transform` (would not scroll).
- Tests: `vi.mock("mermaid")` in `test-setup.ts` with a fake library; real mermaid runs only in the e2e spec (jsdom cannot lay out SVG).
- New: `PlanMarkdown`, `DiagramBlock`, `DiagramDialog`, `diagramTitle`, port `DiagramRenderer` + `createMermaidDiagramRenderer` + `DiagramRendererContext`, `MermaidLibrary`, `mermaidConfig`. Changed: `PlanViewer`.
- Renderer reached through a React context defaulting to the page's singleton, not a prop: tests 14-15 give a fresh one to count loads.
- API, CLI, stored files: none. Dependencies: `mermaid`, `remark-gfm`.
- Out of scope: dark mode, diagrams outside the plan viewer, links in plans (unchanged).
- Assumptions: zoom 25–400% in 25% steps starting at 100%; the source is shown while a diagram loads; a diagram's label is its frontmatter `title`, else "Diagram"; bundle measured once (`vite build` before/after) and reported in the PR, not gated in CI.
- Risk: the Tauri CSP is only exercised by hand (the e2e runs the web UI, which sends no CSP).
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Plan markdown components
---
classDiagram
  class PlanViewer
  class PlanMarkdown {
    markdown: string
  }
  class DiagramBlock {
    source: string
    state: drawing | drawn(svg) | failed(reason)
    showSource: boolean
  }
  class DiagramDialog {
    title: string
    svg: string
    zoom: number
  }
  class DiagramRenderer {
    <<interface>>
    draw(source) Promise~string~
  }
  class createMermaidDiagramRenderer {
    load() Promise~mermaid~
  }
  PlanViewer --> PlanMarkdown
  PlanMarkdown --> DiagramBlock : mermaid blocks
  DiagramBlock --> DiagramRenderer
  DiagramBlock --> DiagramDialog
  createMermaidDiagramRenderer ..|> DiagramRenderer
  class PlanViewer:::changed
  class PlanMarkdown:::new
  class DiagramBlock:::new
  class DiagramDialog:::new
  class DiagramRenderer:::new
  class createMermaidDiagramRenderer:::new
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
```

```mermaid
---
title: Drawing a diagram
---
sequenceDiagram
  box rgb(212,245,212) New
    participant Block as DiagramBlock
    participant Renderer as mermaid DiagramRenderer
  end
  box Unchanged
    participant Lib as mermaid (lazy chunk)
  end
  Block->>Renderer: draw(source)
  Renderer->>Lib: import("mermaid") (first call only)
  Renderer->>Lib: initialize(mermaidConfig(css vars)) (first call only)
  Renderer->>Lib: parse(source)
  alt invalid
    Lib-->>Renderer: throws Error(reason)
    Renderer-->>Block: rejects Error(reason)
    Block->>Block: failed(reason): source + "could not be drawn"
  else valid
    Renderer->>Lib: render("diagram-<n>", source)
    Lib-->>Renderer: { svg }
    Renderer-->>Block: svg
    Block->>Block: drawn(svg)
  end
```

## Types & Signatures

```tsx
// apps/desktop/src/task/PlanMarkdown.tsx
/** A plan file as GitHub-flavoured markdown; ```mermaid blocks drawn. */
export function PlanMarkdown({ markdown }: { markdown: string }): JSX.Element;
```

```tsx
// apps/desktop/src/task/DiagramBlock.tsx
/** A mermaid block: source while drawing, the figure once drawn, the source and reason if it failed. */
export function DiagramBlock({ source }: { source: string }): JSX.Element; // renderer from DiagramRendererContext
```

```ts
// apps/desktop/src/task/diagram-title.ts
/** The `title` of a diagram's frontmatter, if any. */
export function diagramTitle(source: string): string | undefined;
```

```tsx
// apps/desktop/src/dialogs/DiagramDialog.tsx
/** A drawn diagram at natural size, scrollable, zoom 25%..400%. */
export function DiagramDialog({ title, svg, onClose }: { title: string; svg: string; onClose(): void }): JSX.Element;
```

```ts
// apps/desktop/src/app/mermaid-diagram-renderer.ts
export interface DiagramRenderer {
  /** The diagram as SVG markup; rejects with the library's message when it cannot be drawn. */
  draw(source: string): Promise<string>;
}
/** What the renderer uses of `mermaid`. */
export interface MermaidLibrary {
  initialize(config: MermaidConfig): void;
  parse(text: string): Promise<unknown>;
  render(id: string, text: string): Promise<{ svg: string }>;
}
export function mermaidConfig(style: CSSStyleDeclaration): MermaidConfig;
export function createMermaidDiagramRenderer(load: () => Promise<{ default: MermaidLibrary }>): DiagramRenderer;
/** The renderer of the page: loads `mermaid` on its first diagram. */
export const diagramRenderer: DiagramRenderer;
/** The renderer diagram blocks draw with; tests give a fresh one to count loads. */
export const DiagramRendererContext: React.Context<DiagramRenderer>; // default: diagramRenderer
```

```ts
// apps/desktop/src/test-support/fake-mermaid.ts  (vi.mock("mermaid") in test-setup.ts)
/** A stand-in library: draws `<svg><text>source</text></svg>`, throws "Parse error: ..." on a source
 * whose diagram type it does not know, records the config it was initialized with. */
export const fakeMermaid: MermaidLibrary & { config: MermaidConfig | undefined; initializations: number };
```

## Call Stack

Render a plan file:
- `PlanViewer` → `<PlanMarkdown markdown={file.markdown} />`
- `PlanMarkdown` → `<Markdown remarkPlugins={[remarkGfm]} components={{ pre }}>`; `pre` → its `code` child has class `language-mermaid` ? `<DiagramBlock source={text} />` : `<pre>` as before.
- `DiagramBlock` effect → `renderer.draw(source)` → state `drawn(svg)` / `failed(error.message)`; label = `diagramTitle(source) ?? "Diagram"`.
- `DiagramBlock` drawn → `<figure aria-label={label}>` with the SVG (`dangerouslySetInnerHTML`, mermaid's DOMPurify output), `onClick` cancelling clicks on `a`; buttons "Show source"/"Show diagram", "Full size" → `<DiagramDialog title={label} svg={svg} />`.

Renderer (`createMermaidDiagramRenderer`):
- first `draw` → `load()` → `mermaid.initialize(mermaidConfig(getComputedStyle(document.documentElement)))`, memoised promise.
- each `draw` chained on the previous one → `await mermaid.parse(source)` → `mermaid.render("diagram-" + ++n, source)` → `svg`.
- `mermaidConfig` → `{ startOnLoad: false, securityLevel: "strict", htmlLabels: false, theme: "base", fontFamily, themeVariables: { primaryColor: --surface, primaryBorderColor: --border-strong, primaryTextColor: --text, lineColor: --muted, ... } }`.

## Test Plan

Behaviour tests (`PlanViewer.test.tsx` and `DiagramDialog.test.tsx`, React components over the fake mermaid):

1. `it("should render a table in a plan file")`: a GFM table → `table` with the header cells and two rows.
2. `it("should render task list items with checkboxes that cannot be changed")`: `- [x]` / `- [ ]` → two disabled checkboxes, first checked.
3. `it("should draw a mermaid block as a figure labelled by its title")`: frontmatter `title: Modules touched` → `figure "Modules touched"` holding an `svg`, no `pre` with the source.
4. `it("should label a diagram without a title as Diagram")`.
5. `it("should keep a code block in another language as code")`: a `rust` block stays `pre code`.
6. `it("should show a diagram's source while it is drawn")`: before the renderer resolves, the source is in a `pre`.
7. `it("should show the source and the reason when a diagram cannot be drawn")`: "This diagram could not be drawn: Parse error ..." and the source.
8. `it("should draw the other diagrams of a file when one cannot be drawn")`.
9. `it("should show a diagram's source and the diagram again")`: "Show source" → source, button "Show diagram" → figure.
10. `it("should open a diagram at full size")`: "Full size" → dialog "Modules touched" with the svg and "100%".
11. `it("should zoom a full-size diagram between 25% and 400%")`: Zoom in → 125%; at 400% "Zoom in" disabled; at 25% "Zoom out" disabled.
12. `it("should draw diagrams with the strict security level")`: the fake's recorded config has `securityLevel: "strict"`, `startOnLoad: false`.
13. `it("should not follow a link inside a diagram")`: a click on an `a` in the drawn svg is default-prevented.
14. `it("should not load the diagram library for a plan without diagrams")`: fake's `initializations` is 0.
15. `it("should load the diagram library once for several diagrams")`: two blocks → `initializations` is 1, both drawn.

Infrastructure tests (real `mermaid` in Chromium, `e2e-tests/tests/plan-viewer.spec.js` against `factory serve --features web-ui`):

16. `test("a plan's table and diagrams are drawn, and a broken diagram shows its source")`: the fake agent's plan → a `table`, a figure with an `svg` holding the node labels, full size opens, the broken block shows the reason and its source.
17. `test("a diagram cannot run a script or navigate")`: a label `<img src=x onerror=...>` → no script runs, no `img` inside the figure, the label reads `<img src="x">`; clicking a `click … href` node keeps the page's URL.
18. `test("the board does not load the diagram library")`: opening the board requests no `mermaid` chunk; opening the plan does.
