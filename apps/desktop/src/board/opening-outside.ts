import type { MouseEvent } from "react";
import type { AppActions } from "../app/app-context";
import { openOutside } from "../app/open-outside";
import { messageOf } from "../shared/error-message";

/** The click of an anchor to a pull request: it opens outside the app, and a failure is a notice. */
export function openingOutside(app: AppActions, url: string) {
  return (event: MouseEvent) => {
    event.preventDefault();
    openOutside(url).catch((error) => app.notify(messageOf(error)));
  };
}
