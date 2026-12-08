import { render, type RenderResult } from "@testing-library/react";
import type { ReactNode } from "react";
import type { Factory } from "../api/factory";
import { AppContext, type AppActions, type DialogRequest, type RefusalNotice, type Route } from "../app/app-context";
import { refusalNotice } from "../app/refusal-notice";
import { withFactory } from "./render-with-factory";

/** What a screen asked of the app around it, in order. */
export interface AskedOfApp {
  routes: Route[];
  dialogs: (DialogRequest | undefined)[];
  notices: string[];
  refusals: RefusalNotice[];
}

/** Renders `ui` inside an app that only writes down what it is asked: where
 * to go, which dialog to show, what to say. A move it is handed is made,
 * and a refusal written down as the app would say it. For a component on
 * its own, on `factory` (the test's fake unless given); the whole app's
 * behaviour is App's tests. */
export function renderInApp(ui: ReactNode, project = "todo-cli", factory?: Factory): RenderResult & { asked: AskedOfApp } {
  const asked: AskedOfApp = { routes: [], dialogs: [], notices: [], refusals: [] };
  const app: AppActions = {
    project,
    go: (route) => asked.routes.push(route),
    show: (dialog) => asked.dialogs.push(dialog),
    act: async (move) => {
      try {
        await move();
        return true;
      } catch (error) {
        asked.refusals.push(refusalNotice(error));
        return false;
      }
    },
    notify: (text) => asked.notices.push(text),
    refusal: undefined,
    dismissRefusal: () => undefined,
    notice: undefined,
  };
  const inApp = (node: ReactNode) => <AppContext.Provider value={app}>{node}</AppContext.Provider>;
  const rendered = render(inApp(ui), { wrapper: withFactory(factory) });
  // Rendering again keeps the app around the screen.
  return { ...rendered, rerender: (node: ReactNode) => rendered.rerender(inApp(node)), asked };
}
