import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it } from "vitest";
import { startNewFake, TEST_NOW } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { renderInApp } from "../test-support/render-in-app";
import { DiagramDialog } from "./DiagramDialog";

/** The dialog reads nothing of the factory: it opens on an empty board. */
beforeEach(() => {
  startNewFake({ projects: [], clock: fakeClock(TEST_NOW) });
});

it("should zoom a full-size diagram between 25% and 400%", async () => {
  const user = userEvent.setup();
  renderInApp(<DiagramDialog title="Modules touched" svg={DIAGRAM} onClose={() => {}} />);
  const zoomIn = screen.getByRole("button", { name: "Zoom in" });
  const zoomOut = screen.getByRole("button", { name: "Zoom out" });

  await user.click(zoomIn);

  expect([screen.getByText("125%").textContent, drawing().style.width]).toEqual(["125%", "1000px"]);
  for (let step = 0; step < 11; step += 1) {
    await user.click(zoomIn);
  }
  expect([screen.getByText("400%").textContent, drawing().style.width, (zoomIn as HTMLButtonElement).disabled]).toEqual(["400%", "3200px", true]);
  for (let step = 0; step < 15; step += 1) {
    await user.click(zoomOut);
  }
  expect([screen.getByText("25%").textContent, drawing().style.width, (zoomOut as HTMLButtonElement).disabled]).toEqual(["25%", "200px", true]);
});

const DIAGRAM = '<svg viewBox="0 0 800 400" width="100%" style="max-width: 800px;"><g></g></svg>';

function drawing(): SVGSVGElement {
  const svg = screen.getByRole("dialog", { name: "Modules touched" }).querySelector("svg");
  if (!svg) {
    throw new Error("no diagram in the dialog");
  }
  return svg;
}
