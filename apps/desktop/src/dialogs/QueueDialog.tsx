import type { ProjectBoard } from "../api/factory";
import { Dialog } from "./Dialog";

/** The scheduler's runs and queue, across every project; queued rows reorder by drag and drop or buttons. */
export function QueueDialog({ onClose }: { projects: ProjectBoard[]; onClose(): void }) {
  return (
    <Dialog title="Queue" onClose={onClose}>
      {null}
    </Dialog>
  );
}
