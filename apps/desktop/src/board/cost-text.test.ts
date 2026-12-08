import { expect, it } from "vitest";
import { costText, spentText } from "./cost-text";

it("should write dollars with two decimals", () => {
  expect([costText(9.4), costText(23.1), costText(0.86)]).toEqual(["$9.40", "$23.10", "$0.86"]);
});

it("should say nothing if the cost is undefined, zero or absent", () => {
  expect([costText(undefined), costText(0), costText(undefined)]).toEqual([undefined, undefined, undefined]);
});

it("should join the agent's time and the cost, whichever are known", () => {
  expect([spentText("21 m", 9.4), spentText("5 m", undefined), spentText(undefined, 9.4), spentText(undefined, undefined)]).toEqual([
    "21 m · $9.40",
    "5 m",
    "$9.40",
    undefined,
  ]);
});
