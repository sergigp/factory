import { useEffect, useRef, useState } from "react";
import { cancelLinkClicks } from "../task/inert-links";
import { Dialog } from "./Dialog";

const MIN_ZOOM = 25;
const MAX_ZOOM = 400;
const ZOOM_STEP = 25;

interface Props {
  title: string;
  svg: string;
  onClose: () => void;
}

/** A drawn diagram at natural size, scrollable, zoom 25%..400%. */
export function DiagramDialog({ title, svg, onClose }: Props) {
  const drawing = useRef<HTMLDivElement>(null);
  const [zoom, setZoom] = useState(100);

  useEffect(() => {
    const element = drawing.current?.querySelector("svg");
    if (element) {
      sizeTo(element, zoom);
    }
  }, [svg, zoom]);

  return (
    <Dialog
      title={title}
      onClose={onClose}
      wide
      footer={
        <>
          <button type="button" className="button compact" disabled={zoom <= MIN_ZOOM} onClick={() => setZoom(zoom - ZOOM_STEP)}>
            Zoom out
          </button>
          <span className="muted">{zoom}%</span>
          <button type="button" className="button compact" disabled={zoom >= MAX_ZOOM} onClick={() => setZoom(zoom + ZOOM_STEP)}>
            Zoom in
          </button>
          <span className="grow" />
          <button type="button" className="button" onClick={onClose}>
            Close
          </button>
        </>
      }
    >
      <div ref={drawing} className="diagram-full" onClick={cancelLinkClicks} dangerouslySetInnerHTML={{ __html: svg }} />
    </Dialog>
  );
}

/** Sets the diagram's width to its natural width at `zoom`%, so the dialog scrolls over it. */
function sizeTo(svg: SVGSVGElement, zoom: number) {
  const natural = Number(svg.dataset.naturalWidth) || naturalWidth(svg);
  if (natural) {
    svg.dataset.naturalWidth = String(natural);
    svg.style.width = `${(natural * zoom) / 100}px`;
    svg.style.maxWidth = "none";
    svg.style.height = "auto";
  }
}

/** The width the diagram was drawn at: its view box, else the maximum width mermaid gave it. */
function naturalWidth(svg: SVGSVGElement): number | undefined {
  const fromViewBox = Number(svg.getAttribute("viewBox")?.trim().split(/[\s,]+/)[2]);
  if (fromViewBox > 0) {
    return fromViewBox;
  }
  const fromMaxWidth = parseFloat(svg.style.maxWidth);
  return fromMaxWidth > 0 ? fromMaxWidth : undefined;
}
