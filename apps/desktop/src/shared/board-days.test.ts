import { expect, it } from "vitest";
import { boardStart } from "./board-days";

it("should start the board's days at the local midnight six days before today", () => {
  expect(boardStart(new Date(2026, 11, 8, 15, 30))).toEqual(new Date(2026, 11, 2));
});
