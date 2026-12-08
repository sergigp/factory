import type { MermaidConfig } from "mermaid";
import type { MermaidLibrary } from "../app/mermaid-diagram-renderer";

const KNOWN_TYPES = ["flowchart", "graph", "sequenceDiagram", "classDiagram", "stateDiagram-v2"];

/** `mermaid.render` is not re-entrant: the fake refuses a render while another is in progress. */
let rendering = false;

/** A stand-in for `mermaid`, which cannot lay out a diagram in jsdom. */
export interface FakeMermaid extends MermaidLibrary {
  /** The config it was last initialized with. */
  config: MermaidConfig | undefined;
  /** How many times it was initialized. */
  initializations: number;
}

/** A stand-in library: draws `<svg data-source="<the diagram without its frontmatter>">`, throws
 * "Parse error: ..." on a source whose diagram type it does not know and on a render while another
 * is in progress, records the config it was initialized with. */
export const fakeMermaid: FakeMermaid = {
  config: undefined,
  initializations: 0,
  initialize(config) {
    fakeMermaid.config = config;
    fakeMermaid.initializations += 1;
  },
  parse: (text) => {
    const type = withoutFrontmatter(text).split("\n")[0]?.trim() ?? "";
    if (!KNOWN_TYPES.some((known) => type.startsWith(known))) {
      return Promise.reject(new Error(`Parse error: no diagram type detected for: ${type}`));
    }
    return Promise.resolve({});
  },
  render: async (id, text) => {
    if (rendering) {
      throw new Error("render called while another render is in progress");
    }
    rendering = true;
    try {
      await fakeMermaid.parse(text);
      await new Promise((resolve) => setTimeout(resolve, 5));
    } finally {
      rendering = false;
    }
    return { svg: `<svg id="${id}" data-source="${escape(withoutFrontmatter(text))}"></svg>` };
  },
};

function withoutFrontmatter(text: string): string {
  return text.replace(/^---\n[\s\S]*?\n---\n/, "").trimEnd();
}

function escape(text: string): string {
  return text.replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;").replace(/\n/g, "&#10;");
}

/** Forgets what the library was initialized with. */
export function resetFakeMermaid() {
  fakeMermaid.config = undefined;
  fakeMermaid.initializations = 0;
}
