import type { Route } from "../api/factory";

/** "Merges alone" or "Needs a person", with " (set by you)" when a person set it. */
export function routeHeading(route: Route): string {
  void route;
  return "";
}

/** The move that switches the route: its button label and the route it sets. */
export function routeMove(route: Route): { label: string; to: Route["kind"] } {
  void route;
  return { label: "", to: "human" };
}
