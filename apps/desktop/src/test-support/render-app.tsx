import { screen } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { App } from "../App";
import type { WaitingNotifier } from "../app/waiting-notifier";
import { renderWithFactory } from "./render-with-factory";

/** The whole app on the test's fake factory, once its board is on screen, with
 * `notifier` if given and no notifications otherwise. */
export async function renderApp(user: UserEvent = userEvent.setup(), notifier?: WaitingNotifier): Promise<UserEvent> {
  renderWithFactory(<App notifier={notifier ?? null} />);
  await screen.findByRole("button", { name: "New task" });
  return user;
}

/** A task's title button by its heading, after its number if it has one: "#12 Heading". */
export function titled(heading: string): RegExp {
  return new RegExp(`^(#\\d+ )?${heading.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}$`);
}

/** Opens a task from the board by its description, once it is loaded. */
export async function openTask(user: UserEvent, description: string): Promise<void> {
  const [title] = screen.getAllByRole("button", { name: titled(description) });
  if (!title) {
    throw new Error(`no task "${description}" on the board`);
  }
  await user.click(title);
  await screen.findByRole("heading", { name: "Activity" });
}
