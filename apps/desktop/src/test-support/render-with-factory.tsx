import { render, type RenderResult } from "@testing-library/react";
import type { ReactNode } from "react";
import type { Factory } from "../api/factory";
import { FactoryProvider } from "../app/factory-context";
import { theFake } from "./fake-board";

/** Renders `ui` on `factory`, the test's fake unless given. Rendering again
 * keeps the factory around it. */
export function renderWithFactory(ui: ReactNode, factory: Factory = theFake()): RenderResult {
  return render(ui, { wrapper: withFactory(factory) });
}

/** A wrapper that puts what it wraps on `factory`, for `renderHook` and `render`. */
export function withFactory(factory: Factory = theFake()): (props: { children: ReactNode }) => ReactNode {
  return function OnFactory({ children }) {
    return <FactoryProvider factory={factory}>{children}</FactoryProvider>;
  };
}
