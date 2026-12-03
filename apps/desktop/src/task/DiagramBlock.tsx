import { useContext, useEffect, useState } from "react";
import { DiagramRendererContext } from "../app/mermaid-diagram-renderer";
import { diagramTitle } from "./diagram-title";

type Drawing = { state: "drawing" } | { state: "drawn"; svg: string };

/** A mermaid block: source while drawing, the figure once drawn, the source and reason if it failed. */
export function DiagramBlock({ source }: { source: string }) {
  const renderer = useContext(DiagramRendererContext);
  const [drawing, setDrawing] = useState<Drawing>({ state: "drawing" });
  const label = diagramTitle(source) ?? "Diagram";

  useEffect(() => {
    let current = true;
    renderer.draw(source).then((svg) => current && setDrawing({ state: "drawn", svg }));
    return () => {
      current = false;
    };
  }, [renderer, source]);

  if (drawing.state === "drawn") {
    return <figure className="diagram" aria-label={label} dangerouslySetInnerHTML={{ __html: drawing.svg }} />;
  }
  return <Source source={source} />;
}

function Source({ source }: { source: string }) {
  return (
    <pre>
      <code className="language-mermaid">{source}</code>
    </pre>
  );
}
