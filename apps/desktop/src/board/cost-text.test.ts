import { expect, it } from "vitest";
import { costText } from "./cost-text";

it("should write dollars with two decimals", () => {
  expect([costText(9.4), costText(23.1), costText(0.86)]).toEqual(["$9.40", "$23.10", "$0.86"]);
});

it("should say nothing if the cost is null, zero or absent", () => {
  expect([costText(null), costText(0), costText(undefined)]).toEqual([undefined, undefined, undefined]);
});
