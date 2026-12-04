import { useEffect, useRef, useState } from "react";
import type { ProjectBoard, SchedulerStatus } from "../api/factory";
import { count, isWaitingOnYou } from "./task-text";

interface Props {
  projects: ProjectBoard[];
  current: string;
  /** What the scheduler does, or null when it is not known. */
  scheduler: SchedulerStatus | null;
  onSelect(name: string): void;
}

/** Picks the project on screen. Each entry says how much waits there. */
export function ProjectMenu({ projects, current, scheduler, onSelect }: Props) {
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) {
      return;
    }
    const closeOutside = (event: MouseEvent) => {
      if (!root.current?.contains(event.target as Node)) {
        setOpen(false);
      }
    };
    const closeOnEscape = (event: KeyboardEvent) => event.key === "Escape" && setOpen(false);
    document.addEventListener("mousedown", closeOutside);
    document.addEventListener("keydown", closeOnEscape);
    return () => {
      document.removeEventListener("mousedown", closeOutside);
      document.removeEventListener("keydown", closeOnEscape);
    };
  }, [open]);

  return (
    <div className="menu" ref={root}>
      <button type="button" className="menu-button" aria-haspopup="menu" aria-expanded={open} onClick={() => setOpen(!open)}>
        {current}
        <svg aria-hidden="true" width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" strokeWidth="1.6">
          <path d="M2 3.5l3 3 3-3" />
        </svg>
      </button>
      {open && (
        <div className="menu-list" role="menu">
          {projects.map((project) => (
            <button
              key={project.name}
              type="button"
              role="menuitemradio"
              aria-checked={project.name === current}
              className="menu-item"
              onClick={() => {
                onSelect(project.name);
                setOpen(false);
              }}
            >
              <span className="strong grow">{project.name}</span>
              <span className={summaryTone(project, scheduler)}>{summary(project, scheduler)}</span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

function summary(project: ProjectBoard, scheduler: SchedulerStatus | null): string {
  const waiting = project.tasks.filter((task) => isWaitingOnYou(task, scheduler, project.name)).length;
  if (waiting > 0) {
    return `${waiting} waiting on you`;
  }
  const open = project.tasks.filter((task) => task.phase !== "closed" && task.phase !== "cancelled").length;
  return open > 0 ? count(open, "open task") : "No open tasks";
}

function summaryTone(project: ProjectBoard, scheduler: SchedulerStatus | null): string {
  return project.tasks.some((task) => isWaitingOnYou(task, scheduler, project.name)) ? "tone-human strong" : "muted";
}
