import type { Route } from "../api/factory";

/** "Merges alone" or "Needs a person", with " (set by you)" when a person set it. */
export function routeHeading(route: Route): string {
  const name = routeName(route.kind);
  return route.set_by_person ? `${name} (set by you)` : name;
}

/** "Merges alone" or "Needs a person". */
export function routeName(kind: Route["kind"]): string {
  return kind === "auto" ? "Merges alone" : "Needs a person";
}

/** The move that switches the route: its button label and the route it sets. */
export function routeMove(route: Route): { label: string; to: Route["kind"] } {
  return route.kind === "auto" ? { label: "Needs a person", to: "human" } : { label: "Can merge alone", to: "auto" };
}
