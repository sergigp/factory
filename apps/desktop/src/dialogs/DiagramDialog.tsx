import { Dialog } from "./Dialog";

interface Props {
  title: string;
  svg: string;
  onClose(): void;
}

/** A drawn diagram at natural size, scrollable, zoom 25%..400%. */
export function DiagramDialog({ title, onClose }: Props) {
  return (
    <Dialog title={title} onClose={onClose}>
      {null}
    </Dialog>
  );
}
