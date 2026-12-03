import { Dialog } from "./Dialog";

interface Props {
  title: string;
  svg: string;
  onClose(): void;
}

/** A drawn diagram at natural size, scrollable, zoom 25%..400%. */
export function DiagramDialog({ title, svg, onClose }: Props) {
  return (
    <Dialog
      title={title}
      onClose={onClose}
      wide
      footer={
        <>
          <span className="muted">100%</span>
          <span className="grow" />
          <button type="button" className="button" onClick={onClose}>
            Close
          </button>
        </>
      }
    >
      <div className="diagram-full" dangerouslySetInnerHTML={{ __html: svg }} />
    </Dialog>
  );
}
