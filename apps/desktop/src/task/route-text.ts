import type { Route, RouteKind } from "../api/factory";

/** "Merges alone", "Needs a person" or "Unknown route", with " (set by you)" when a person set it. */
export function routeHeading(route: Route): string {
  const name = routeName(route.kind);
  return route.set_by_person ? `${name} (set by you)` : name;
}

/** "Merges alone", "Needs a person" or "Unknown route". */
export function routeName(kind: Route["kind"]): string {
  switch (kind) {
    case "auto":
      return "Merges alone";
    case "human":
      return "Needs a person";
    case "unknown":
      return "Unknown route";
  }
}

/** The move that switches the route: its button label and the route it sets; undefined for a route the app does not know. */
export function routeMove(route: Route): { label: string; to: RouteKind } | undefined {
  switch (route.kind) {
    case "auto":
      return { label: "Needs a person", to: "human" };
    case "human":
      return { label: "Can merge alone", to: "auto" };
    case "unknown":
      return undefined;
  }
}
