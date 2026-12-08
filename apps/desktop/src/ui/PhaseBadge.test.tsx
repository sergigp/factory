import { render } from "@testing-library/react";
import { expect, it } from "vitest";
import { PHASES, type Phase } from "../api/factory";
import { phaseLabel } from "../board/phase-label";
import { PhaseBadge } from "./PhaseBadge";

it("should label every phase with its name and its own colours", () => {
  const phases: Phase[] = [...PHASES, "cancelled"];

  const badges = phases.map((phase) => render(<PhaseBadge phase={phase} />).container.firstElementChild!);

  expect(badges.map((badge, index) => [badge.textContent, badge.classList.contains(`badge-${phases[index]}`)])).toEqual(phases.map((phase) => [phaseLabel(phase), true]));
  expect(new Set(badges.map((badge) => badge.className)).size).toBe(phases.length);
});
