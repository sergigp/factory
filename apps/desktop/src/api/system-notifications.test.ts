import { mockIPC } from "@tauri-apps/api/mocks";
import { afterEach, expect, it, vi } from "vitest";
import { createTauriNotifications, type NotificationTarget } from "./system-notifications";

const NOTIFICATION = {
  title: "todo-cli: add-tags",
  body: "The plan is ready for you to judge.",
  target: { project: "todo-cli", task: "add-tags" },
};

afterEach(() => {
  vi.unstubAllGlobals();
});

it("should show a notification if the system lets the app", async () => {
  const shell = fakeShell({ granted: true });

  await createTauriNotifications().show(NOTIFICATION);

  expect(shell.shown).toEqual([
    { title: "todo-cli: add-tags", body: "The plan is ready for you to judge.", extra: { project: "todo-cli", task: "add-tags" } },
  ]);
});

it("should ask the human once, before the first notification", async () => {
  const shell = fakeShell({ granted: false, answer: "granted" });
  const notifications = createTauriNotifications();

  await notifications.show(NOTIFICATION);
  await notifications.show(NOTIFICATION);

  expect([shell.asked, shell.shown.length]).toEqual([1, 2]);
});

it("should show nothing if the human refused", async () => {
  const shell = fakeShell({ granted: false, answer: "denied" });

  await createTauriNotifications().show(NOTIFICATION);

  expect(shell.shown).toEqual([]);
});

it("should show nothing if the system cannot say whether it may", async () => {
  const shell = fakeShell({ granted: new Error("no notification plugin") });

  await createTauriNotifications().show(NOTIFICATION);

  expect(shell.shown).toEqual([]);
});

it("should say nothing if the system fails to show a notification", async () => {
  fakeShell({ granted: true, notify: new Error("no notification daemon") });

  await expect(createTauriNotifications().show(NOTIFICATION)).resolves.toBeUndefined();
});

it("should open the task of a notification the human clicks", async () => {
  const shell = fakeShell({ granted: true });
  const opened: NotificationTarget[] = [];
  createTauriNotifications().onOpen((target) => opened.push(target));
  await settled();

  shell.perform({ actionId: "tap", notification: { extra: { project: "todo-cli", task: "add-tags" } } });

  expect(opened).toEqual([{ project: "todo-cli", task: "add-tags" }]);
});

it("should open the project of a notification about a project the human clicks", async () => {
  const shell = fakeShell({ granted: true });
  const opened: NotificationTarget[] = [];
  createTauriNotifications().onOpen((target) => opened.push(target));
  await settled();

  shell.perform({ actionId: "tap", notification: { extra: { project: "yarrtube", task: null } } });

  expect(opened).toEqual([{ project: "yarrtube", task: undefined }]);
});

it("should ignore an action that is not a click, or a notification about nothing it knows", async () => {
  const shell = fakeShell({ granted: true });
  const opened: NotificationTarget[] = [];
  createTauriNotifications().onOpen((target) => opened.push(target));
  await settled();

  shell.perform({ actionId: "dismiss", notification: { extra: { project: "todo-cli", task: "add-tags" } } });
  shell.perform({ actionId: "tap", notification: { extra: { project: "todo-cli" } } });
  shell.perform({ actionId: "tap" });

  expect(opened).toEqual([]);
});

it("should stop listening to clicks when asked", async () => {
  const shell = fakeShell({ granted: true });
  const stop = createTauriNotifications().onOpen(() => undefined);
  await settled();

  stop();
  await settled();

  expect(shell.removed).toEqual(["actionPerformed"]);
});

interface ShellOptions {
  /** Whether the app may already show notifications, or what asking fails with. */
  granted: boolean | Error;
  /** What the human answers when asked. */
  answer?: "granted" | "denied";
  /** What showing a notification fails with. */
  notify?: Error;
}

/** The desktop app's shell, as far as the notification plugin goes: the
 * `Notification` it puts in the window, and its commands. It keeps what it
 * was asked to show and how often it asked the human, and clicks. */
function fakeShell({ granted, answer = "denied", notify }: ShellOptions) {
  const shell = {
    shown: [] as unknown[],
    asked: 0,
    removed: [] as string[],
    listeners: [] as { event: string; handler: { onmessage(payload: unknown): void } }[],
    perform: (action: unknown) =>
      shell.listeners.filter((listener) => listener.event === "actionPerformed").forEach((listener) => listener.handler.onmessage(action)),
  };
  vi.stubGlobal("Notification", {
    permission: "default",
    requestPermission: () => {
      shell.asked += 1;
      granted = answer === "granted";
      return Promise.resolve(answer);
    },
  });
  mockIPC((command, args) => {
    const payload = args as Record<string, unknown>;
    switch (command) {
      case "plugin:notification|is_permission_granted":
        if (granted instanceof Error) {
          throw granted;
        }
        return granted;
      case "plugin:notification|notify":
        if (notify) {
          throw notify;
        }
        shell.shown.push(payload.options);
        return null;
      case "plugin:notification|register_listener":
        shell.listeners.push(payload as (typeof shell.listeners)[number]);
        return null;
      case "plugin:notification|remove_listener":
        shell.removed.push(String(payload.event));
        return null;
      default:
        throw new Error(`unexpected command ${command}`);
    }
  });
  return shell;
}

function settled(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}
