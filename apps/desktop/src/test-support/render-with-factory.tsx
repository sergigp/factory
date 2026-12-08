import { render, type RenderResult } from "@testing-library/react";
import type { ReactNode } from "react";
import type { Clock } from "../api/clock";
import type { Factory } from "../api/factory";
import { ClockProvider } from "../app/clock-context";
import { FactoryProvider } from "../app/factory-context";
import { DiagramRendererContext } from "../app/mermaid-diagram-renderer";
import { theClock, theFake } from "./fake-board";
import { fakeDiagramRenderer } from "./fake-mermaid";

/** Renders `ui` on `factory`, the test's fake unless given, as `withFactory`
 * puts it. Rendering again keeps the factory around it. */
export function renderWithFactory(ui: ReactNode, factory: Factory = theFake()): RenderResult {
  return render(ui, { wrapper: withFactory(factory) });
}

/** A wrapper that puts what it wraps where `main.tsx` puts the app: on
 * `factory` (the test's fake unless given), reading the time on `clock`
 * (the test's), drawing diagrams with a fake `mermaid`. For `renderHook`
 * and `render`. */
export function withFactory(factory: Factory = theFake(), clock: Clock = theClock()): (props: { children: ReactNode }) => ReactNode {
  const renderer = fakeDiagramRenderer();
  return function OnFactory({ children }) {
    return (
      <ClockProvider clock={clock}>
        <FactoryProvider factory={factory}>
          <DiagramRendererContext value={renderer}>{children}</DiagramRendererContext>
        </FactoryProvider>
      </ClockProvider>
    );
  };
}
