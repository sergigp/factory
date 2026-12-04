import type { MouseEvent } from "react";

/** Cancels a click on a link inside a drawn diagram: it would navigate the app's window away. */
export function cancelLinkClicks(event: MouseEvent) {
  if (event.target instanceof Element && event.target.closest("a")) {
    event.preventDefault();
  }
}
