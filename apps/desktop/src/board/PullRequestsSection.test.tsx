import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { boardTask, theClock } from "../test-support/fake-board";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { renderInApp } from "../test-support/render-in-app";
import { PullRequestsSection } from "./PullRequestsSection";

it("should show a review's wait, checks, review state and pull request", async () => {
  renderInApp(<PullRequestsSection tasks={[{ ...(await boardTask("sort-by-created-date")), waiting_for: "checks" }]} />);

  const row = screen.getByRole("listitem");
  expect(within(row).getByText("Review")).toBeInTheDocument();
  expect(within(row).getByRole("button", { name: /^#\d+ A --sort created option on the list command\.$/ })).toBeInTheDocument();
  expect(within(row).getByText("watching for CI and review comments")).toBeInTheDocument();
  expect(within(row).getByText("✓ 2")).toBeInTheDocument();
  expect(within(row).getByText("1 running")).toBeInTheDocument();
  expect(within(row).getByText("no review yet")).toBeInTheDocument();
  expect(within(row).getByRole("link", { name: "PR ↗" })).toHaveAttribute("href", "https://github.com/sample/todo-cli/pull/14");
  expect(screen.getByRole("region", { name: "Pull requests" })).toHaveTextContent("the factory watches CI and reviews · no agent slot used");
});

it("should show a merging task's wait", async () => {
  renderInApp(<PullRequestsSection tasks={[await boardTask("todo-stats")]} />);

  const row = screen.getByRole("listitem");
  expect(within(row).getByText("Merging")).toBeInTheDocument();
  expect(within(row).getByText("merges when CI is green")).toBeInTheDocument();
  expect(within(row).getByText("✓ 3")).toBeInTheDocument();
  expect(within(row).getByText("approved")).toBeInTheDocument();
});

it("should show no checks if the pull request was not read yet", async () => {
  renderInApp(<PullRequestsSection tasks={[{ ...(await boardTask("sort-by-created-date")), pull_request_status: null }]} />);

  const row = screen.getByRole("listitem");
  expect([within(row).queryByText(/✓|running|failed/), within(row).queryByText("no review yet")]).toEqual([null, null]);
});

it("should open the pull request from its button", async () => {
  const window = fakeDesktopWindow();
  renderInApp(<PullRequestsSection tasks={[await boardTask("sort-by-created-date")]} />);

  await userEvent.click(screen.getByRole("link", { name: "PR ↗" }));

  await waitFor(() => expect(window.opened).toEqual(["https://github.com/sample/todo-cli/pull/14"]));
});

it("should show the pull request button without its number", async () => {
  renderInApp(<PullRequestsSection tasks={[{ ...(await boardTask("sort-by-created-date")), pull_request_url: "https://github.com/sample/todo-cli/pull/48" }]} />);

  const link = screen.getByRole("link", { name: "PR ↗" });

  expect(link).toHaveAttribute("title", "Open the pull request on GitHub");
  expect([link.firstElementChild?.tagName, link.firstElementChild?.getAttribute("aria-hidden")]).toEqual(["svg", "true"]);
  expect(screen.getByRole("listitem")).not.toHaveTextContent("#48");
});

it("should show a pull request's cost before its time", async () => {
  const updated = new Date(theClock().now().getTime() - 12 * 60_000 - 5_000).toISOString();
  renderInApp(<PullRequestsSection tasks={[{ ...(await boardTask("sort-by-created-date")), cost_usd: 25.24, updated_at: updated }]} />);

  expect(screen.getByRole("listitem")).toHaveTextContent(/\$25\.24.*12 m/);
});
