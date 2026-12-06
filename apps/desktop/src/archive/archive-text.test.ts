import { expect, it } from "vitest";
import { tookText } from "./archive-text";

it("should say agent time in hours and minutes", () => {
  expect([null, 0, 59, 2400, 11400, 14700].map(tookText)).toEqual(["—", "—", "<1 m", "40 m", "3 h 10 m", "4 h 05 m"]);
});
