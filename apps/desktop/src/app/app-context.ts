import { createContext, useContext } from "react";

export type Route = { name: "board" } | { name: "archive" } | { name: "task"; slug: string; from?: "archive" };

export type DialogRequest =
  | { name: "new-task"; copy?: { description: string; images: File[] } }
  | { name: "cancel"; slug: string }
  | { name: "settings" }
  | { name: "log"; slug: string; log: string }
  | { name: "queue" };

/** A refusal as the app says it. `detail` is the factory's own message,
 * shown only when the app has no words of its own for it. */
export interface RefusalNotice {
  title: string;
  detail: string | undefined;
}

/** What every screen can do without knowing where it is shown. */
export interface AppActions {
  /** The project on screen. */
  project: string;
  go: (route: Route) => void;
  show: (dialog: DialogRequest | undefined) => void;
  /** Makes a move in the factory. A refusal goes to the banner, in the
   * factory's words. Resolves to whether the move went through. */
  act: (move: () => Promise<unknown>) => Promise<boolean>;
  /** Says something in passing, at the bottom of the window. */
  notify: (text: string) => void;
  /** The last refusal, until it is dismissed or a move goes through. */
  refusal: RefusalNotice | undefined;
  dismissRefusal: () => void;
  notice: string | undefined;
}

export const AppContext = createContext<AppActions | undefined>(undefined);

export function useApp(): AppActions {
  const app = useContext(AppContext);
  if (!app) {
    throw new Error("useApp is used outside the app");
  }
  return app;
}
