import { expect, it } from "vitest";
import { costShares } from "./cost-shares";

const NOTHING = { planning: 0, building: 0, verification: 0, publishing: 0, review: 0 };

it("should share the cost by phase in whole percents", () => {
  const shares = costShares({ planning: 1, building: 2, verification: 3, publishing: 1, review: 1 });

  expect(shares).toEqual([
    { phase: "planning", label: "Planning", fraction: 0.125, percent: 13 },
    { phase: "building", label: "Building", fraction: 0.25, percent: 25 },
    { phase: "verification", label: "Verification", fraction: 0.375, percent: 38 },
    { phase: "publishing", label: "Publishing", fraction: 0.125, percent: 13 },
    { phase: "review", label: "Review", fraction: 0.125, percent: 13 },
  ]);
});

it("should leave out phases with no cost", () => {
  expect(costShares({ ...NOTHING, building: 4 })).toEqual([{ phase: "building", label: "Building", fraction: 1, percent: 100 }]);
});

it("should leave out phases whose share rounds to zero", () => {
  expect(costShares({ ...NOTHING, planning: 100, building: 299, review: 1 })).toEqual([
    { phase: "planning", label: "Planning", fraction: 0.25, percent: 25 },
    { phase: "building", label: "Building", fraction: 0.7475, percent: 75 },
  ]);
});

it("should share nothing when nothing was spent", () => {
  expect(costShares(NOTHING)).toEqual([]);
});
