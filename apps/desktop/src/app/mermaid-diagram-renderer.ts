import { createContext, useContext } from "react";
import type { MermaidConfig } from "mermaid";

/** Mermaid's theme variables, from the app's CSS custom properties. */
const THEME_VARIABLES: Record<string, string> = {
  background: "--surface",
  primaryColor: "--ground",
  primaryBorderColor: "--border-strong",
  primaryTextColor: "--text",
  secondaryColor: "--agent-soft",
  tertiaryColor: "--sunken",
  clusterBkg: "--sunken",
  clusterBorder: "--border",
  lineColor: "--muted",
  textColor: "--text",
};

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

/** How the app asks `mermaid` to draw: inert diagrams, in the app's colours. A diagram's text is an
 * agent's: `strict` turns click directives off and sanitises the output, and labels are SVG text, not
 * HTML, since `strict` alone still lets a sanitised `<img>` from a label into the page. */
export function mermaidConfig(style: CSSStyleDeclaration): MermaidConfig {
  const themeVariables = Object.fromEntries(
    Object.entries(THEME_VARIABLES)
      .map(([variable, property]): [string, string] => [variable, style.getPropertyValue(property).trim()])
      .filter(([, value]) => value !== ""),
  );
  return {
    startOnLoad: false,
    securityLevel: "strict",
    htmlLabels: false,
    theme: "base",
    ...(style.fontFamily ? { fontFamily: style.fontFamily } : {}),
    themeVariables: { fontSize: "13px", ...themeVariables },
  };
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

/** The renderer of the page: loads `mermaid`, in a chunk of its own, on its first diagram. */
export function createPageDiagramRenderer(): DiagramRenderer {
  return createMermaidDiagramRenderer(() => import("mermaid"));
}

/** The renderer the diagrams of a plan are drawn with. Chosen once, by
 * whoever starts the app: the page's, or a test's. */
export const DiagramRendererContext = createContext<DiagramRenderer | undefined>(undefined);

export function useDiagramRenderer(): DiagramRenderer {
  const renderer = useContext(DiagramRendererContext);
  if (!renderer) {
    throw new Error("useDiagramRenderer is used outside a DiagramRendererContext");
  }
  return renderer;
}

async function initialized(load: () => Promise<{ default: MermaidLibrary }>): Promise<MermaidLibrary> {
  const { default: mermaid } = await load();
  mermaid.initialize(mermaidConfig(getComputedStyle(document.documentElement)));
  return mermaid;
}
