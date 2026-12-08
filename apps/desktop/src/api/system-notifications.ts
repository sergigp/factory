import { invoke } from "@tauri-apps/api/core";
import { isPermissionGranted, onAction, requestPermission } from "@tauri-apps/plugin-notification";

/** What a notification is about, and what a click on it opens: a task,
 * or a project when `task` is undefined. */
export interface NotificationTarget {
  project: string;
  task: string | undefined;
}

export interface SystemNotification {
  title: string;
  body: string;
  target: NotificationTarget;
}

/** The notifications of the system the app runs on. */
export interface SystemNotifications {
  /** Shows a notification, if the human lets the app show them. Refused,
   * or if the system cannot show it, it shows nothing and says nothing. */
  show(notification: SystemNotification): Promise<void>;
  /** Calls `listener` when the human clicks a notification, with the task
   * or project it was about. Returns how to stop. */
  onOpen(listener: (target: NotificationTarget) => void): () => void;
}

/** The click on a notification itself, as the plugin names it. */
const TAP = "tap";
/** The plugin's command that shows a notification. Its `sendNotification`
 * calls it without waiting, so a failure there cannot be caught. */
const NOTIFY = "plugin:notification|notify";

/** The system's notifications, through the desktop app's shell. The human
 * is asked once whether the app may show them, before the first one. */
export function createTauriNotifications(): SystemNotifications {
  let allowed: Promise<boolean> | undefined;

  return {
    show: async ({ title, body, target }) => {
      allowed ??= askPermission();
      if (await allowed) {
        // The shell carries `extra` as JSON: a project's notification says `task: null`.
        const extra = { project: target.project, task: target.task ?? null };
        await invoke(NOTIFY, { options: { title, body, extra } }).catch(() => undefined);
      }
    },
    onOpen: (listener) => {
      const listening = onAction((performed) => {
        const target = performed.actionId === TAP ? targetOf(performed.notification?.extra) : undefined;
        if (target) {
          listener(target);
        }
      }).catch(() => undefined);
      return () => {
        void listening.then((registered) => registered?.unregister()).catch(() => undefined);
      };
    },
  };
}

async function askPermission(): Promise<boolean> {
  try {
    return (await isPermissionGranted()) || (await requestPermission()) === "granted";
  } catch {
    return false;
  }
}

/** What a clicked notification was about: a task, or a project when its
 * `task` is null. One that says neither is ignored. */
function targetOf(extra: Record<string, unknown> | undefined): NotificationTarget | undefined {
  return typeof extra?.project === "string" && (typeof extra.task === "string" || extra.task === null)
    ? { project: extra.project, task: extra.task ?? undefined }
    : undefined;
}
