import { useContext, useEffect, useState } from "react";
import { DiagramRendererContext } from "../app/mermaid-diagram-renderer";
import { DiagramDialog } from "../dialogs/DiagramDialog";
import { diagramTitle } from "./diagram-title";
import { cancelLinkClicks } from "./inert-links";

type Drawing = { state: "drawing" } | { state: "drawn"; svg: string } | { state: "failed"; reason: string };

/** A mermaid block: source while drawing, the figure once drawn, the source and reason if it failed. */
export function DiagramBlock({ source }: { source: string }) {
  const renderer = useContext(DiagramRendererContext);
  const [drawing, setDrawing] = useState<Drawing>({ state: "drawing" });
  const label = diagramTitle(source) ?? "Diagram";

  useEffect(() => {
    let current = true;
    renderer.draw(source).then(
      (svg) => current && setDrawing({ state: "drawn", svg }),
      (error: unknown) => current && setDrawing({ state: "failed", reason: reasonOf(error) }),
    );
    return () => {
      current = false;
    };
  }, [renderer, source]);

  if (drawing.state === "drawn") {
    return <DrawnDiagram label={label} source={source} svg={drawing.svg} />;
  }
  if (drawing.state === "failed") {
    return (
      <div className="diagram-failed">
        <p className="diagram-reason">This diagram could not be drawn: {drawing.reason}</p>
        <Source source={source} />
      </div>
    );
  }
  return <Source source={source} />;
}

function DrawnDiagram({ label, source, svg }: { label: string; source: string; svg: string }) {
  const [showSource, setShowSource] = useState(false);
  const [fullSize, setFullSize] = useState(false);
  return (
    <figure className="diagram" aria-label={label}>
      <div className="diagram-tools">
        <button type="button" className="button compact" onClick={() => setShowSource(!showSource)}>
          {showSource ? "Show diagram" : "Show source"}
        </button>
        <button type="button" className="button compact" onClick={() => setFullSize(true)}>
          Full size
        </button>
      </div>
      {showSource ? <Source source={source} /> : <div className="diagram-drawing" onClick={cancelLinkClicks} dangerouslySetInnerHTML={{ __html: svg }} />}
      {fullSize && <DiagramDialog title={label} svg={svg} onClose={() => setFullSize(false)} />}
    </figure>
  );
}

function Source({ source }: { source: string }) {
  return (
    <pre>
      <code className="language-mermaid">{source}</code>
    </pre>
  );
}

function reasonOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
