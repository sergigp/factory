import { expect, it } from "vitest";
import type { Route } from "../api/factory";
import { routeHeading, routeMove } from "./route-text";

it("should name the route and the move that changes it", () => {
  const routes: Route[] = [
    { kind: "auto", reasons: [], set_by_person: false },
    { kind: "human", reasons: ["no complexity reported"], set_by_person: false },
    { kind: "human", reasons: ["forced by a person"], set_by_person: true },
    { kind: "auto", reasons: [], set_by_person: true },
  ];

  expect(routes.map((route) => [routeHeading(route), routeMove(route)])).toEqual([
    ["Merges alone", { label: "Needs a person", to: "human" }],
    ["Needs a person", { label: "Can merge alone", to: "auto" }],
    ["Needs a person (set by you)", { label: "Can merge alone", to: "auto" }],
    ["Merges alone (set by you)", { label: "Needs a person", to: "human" }],
  ]);
});

it("should name a route the app does not know, with no move to change it", () => {
  const route: Route = { kind: "unknown", reasons: [], set_by_person: true };

  expect([routeHeading(route), routeMove(route)]).toEqual(["Unknown route (set by you)", undefined]);
});
