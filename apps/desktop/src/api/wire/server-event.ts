/** The server's JSON for one of its events. */
export interface WireServerEvent {
  project: string;
  task: string | null;
  kind: "changed" | "waits-on-human" | "agent-started" | "agent-finished" | "run-failed";
}
