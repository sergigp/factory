import { invoke } from "@tauri-apps/api/core";

/** A repository the factory is set up for. Mirrors the core's ProjectView. */
export interface Project {
  name: string;
  repository: string;
}

export function listProjects(): Promise<Project[]> {
  return invoke<Project[]>("list_projects");
}
