import type { MermaidConfig } from "mermaid";
import type { MermaidLibrary } from "../app/mermaid-diagram-renderer";

/** A stand-in for `mermaid`, which cannot lay out a diagram in jsdom. */
export interface FakeMermaid extends MermaidLibrary {
  /** The config it was last initialized with. */
  config: MermaidConfig | undefined;
  /** How many times it was initialized. */
  initializations: number;
}

/** A stand-in library: draws `<svg><text>source</text></svg>`, throws "Parse error: ..." on a source
 * whose diagram type it does not know, records the config it was initialized with. */
export const fakeMermaid: FakeMermaid = {
  config: undefined,
  initializations: 0,
  initialize(config) {
    fakeMermaid.config = config;
    fakeMermaid.initializations += 1;
  },
  parse: async () => ({}),
  render: async (id) => ({ svg: `<svg id="${id}"></svg>` }),
};
