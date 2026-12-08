import { expect, it } from "vitest";
import { tookText, wholeDollars } from "./archive-text";

it("should say a cost in whole dollars", () => {
  expect([0, 26.2, 897.5, 1204].map(wholeDollars)).toEqual(["$0", "$26", "$898", "$1,204"]);
});

it("should say agent time in hours and minutes", () => {
  expect([undefined, 0, 59, 2400, 11400, 14700].map(tookText)).toEqual(["—", "—", "<1 m", "40 m", "3 h 10 m", "4 h 05 m"]);
});
