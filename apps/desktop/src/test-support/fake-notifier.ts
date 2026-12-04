import type { NotificationTarget } from "../api/system-notifications";
import type { WaitingNotifier } from "../app/waiting-notifier";

/** A notifier whose clicks the test makes: `click` opens the task of a
 * notification as a click on it would, once the app has started it. */
export function fakeNotifier(): { notifier: WaitingNotifier; click(target: NotificationTarget): void } {
  let open: ((target: NotificationTarget) => void) | null = null;
  return {
    notifier: {
      start: (listener) => {
        open = listener;
        return () => {
          open = null;
        };
      },
    },
    click: (target) => {
      if (!open) {
        throw new Error("the app has not started its notifier");
      }
      open(target);
    },
  };
}
