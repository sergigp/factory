import { render, type RenderResult } from "@testing-library/react";
import type { ReactNode } from "react";
import { AppContext, type AppActions, type DialogRequest, type RefusalNotice, type Route } from "../app/app-context";
import { refusalNotice } from "../app/refusal-notice";

/** What a screen asked of the app around it, in order. */
export interface AskedOfApp {
  routes: Route[];
  dialogs: (DialogRequest | null)[];
  notices: string[];
  refusals: RefusalNotice[];
}

/** Renders `ui` inside an app that only writes down what it is asked: where
 * to go, which dialog to show, what to say. A move it is handed is made,
 * and a refusal written down as the app would say it. For a component on
 * its own; the whole app's behaviour is App's tests. */
export function renderInApp(ui: ReactNode, project = "todo-cli"): RenderResult & { asked: AskedOfApp } {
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
    refusal: null,
    dismissRefusal: () => undefined,
    notice: null,
  };
  return { ...render(<AppContext.Provider value={app}>{ui}</AppContext.Provider>), asked };
}
