import { createContext } from "react";
import type { MermaidConfig } from "mermaid";

/** What the renderer uses of the `mermaid` library. */
export interface MermaidLibrary {
  initialize(config: MermaidConfig): void;
  parse(text: string): Promise<unknown>;
  render(id: string, text: string): Promise<{ svg: string }>;
}

/** Draws diagrams from their text. */
export interface DiagramRenderer {
  /** The diagram as SVG markup; rejects with the library's message when it cannot be drawn. */
  draw(source: string): Promise<string>;
}

/** How the app asks `mermaid` to draw: inert diagrams, in the app's colours. */
export function mermaidConfig(style: CSSStyleDeclaration): MermaidConfig {
  return { fontFamily: style.fontFamily };
}

/** A renderer over `mermaid`, loaded by `load` on its first diagram. */
export function createMermaidDiagramRenderer(load: () => Promise<{ default: MermaidLibrary }>): DiagramRenderer {
  let library: Promise<MermaidLibrary> | undefined;
  let queue: Promise<unknown> = Promise.resolve();
  let drawn = 0;
  return {
    draw: (source) => {
      const loaded = (library ??= initialized(load));
      const drawing = queue.then(async () => {
        const mermaid = await loaded;
        await mermaid.parse(source);
        drawn += 1;
        const { svg } = await mermaid.render(`diagram-${drawn}`, source);
        return svg;
      });
      // One at a time: `mermaid.render` is not re-entrant.
      queue = drawing.catch(() => undefined);
      return drawing;
    },
  };
}

/** The renderer of the page: loads `mermaid` on its first diagram. */
export const diagramRenderer: DiagramRenderer = createMermaidDiagramRenderer(() => import("mermaid"));

/** The renderer the diagrams of a plan are drawn with. */
export const DiagramRendererContext = createContext<DiagramRenderer>(diagramRenderer);

async function initialized(load: () => Promise<{ default: MermaidLibrary }>): Promise<MermaidLibrary> {
  const { default: mermaid } = await load();
  mermaid.initialize(mermaidConfig(getComputedStyle(document.documentElement)));
  return mermaid;
}
