import type { MermaidConfig } from "mermaid";
import { createMermaidDiagramRenderer, type DiagramRenderer, type MermaidLibrary } from "../app/mermaid-diagram-renderer";

const KNOWN_TYPES = ["flowchart", "graph", "sequenceDiagram", "classDiagram", "stateDiagram-v2"];

/** A stand-in for `mermaid`, which cannot lay out a diagram in jsdom. */
export interface FakeMermaid extends MermaidLibrary {
  /** The config it was last initialized with. */
  readonly config: MermaidConfig | undefined;
  /** How many times it was initialized. */
  readonly initializations: number;
}

/** A stand-in library: draws `<svg data-source="<the diagram without its frontmatter>">`, throws
 * "Parse error: ..." on a source whose diagram type it does not know and on a render while another
 * is in progress (`mermaid.render` is not re-entrant), records the config it was initialized with. */
export function createFakeMermaid(): FakeMermaid {
  let config: MermaidConfig | undefined;
  let initializations = 0;
  let rendering = false;
  const parse = (text: string): Promise<unknown> => {
    const type = withoutFrontmatter(text).split("\n")[0]?.trim() ?? "";
    if (!KNOWN_TYPES.some((known) => type.startsWith(known))) {
      return Promise.reject(new Error(`Parse error: no diagram type detected for: ${type}`));
    }
    return Promise.resolve({});
  };
  return {
    get config() {
      return config;
    },
    get initializations() {
      return initializations;
    },
    initialize(given) {
      config = given;
      initializations += 1;
    },
    parse,
    render: async (id, text) => {
      if (rendering) {
        throw new Error("render called while another render is in progress");
      }
      rendering = true;
      try {
        await parse(text);
        await new Promise((resolve) => setTimeout(resolve, 5));
      } finally {
        rendering = false;
      }
      return { svg: `<svg id="${id}" data-source="${escape(withoutFrontmatter(text))}"></svg>` };
    },
  };
}

/** The app's renderer, drawing with `mermaid` (a new fake unless given). */
export function fakeDiagramRenderer(mermaid: MermaidLibrary = createFakeMermaid()): DiagramRenderer {
  return createMermaidDiagramRenderer(() => Promise.resolve({ default: mermaid }));
}

function withoutFrontmatter(text: string): string {
  return text.replace(/^---\n[\s\S]*?\n---\n/, "").trimEnd();
}

function escape(text: string): string {
  return text.replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;").replace(/\n/g, "&#10;");
}
