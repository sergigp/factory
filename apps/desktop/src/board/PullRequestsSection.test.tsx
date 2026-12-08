import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import type { PullRequestStatus } from "../api/factory";
import type { FakeTask } from "../api/fake-task";
import { TEST_NOW, boardTask, startNewFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { fakeDesktopWindow } from "../test-support/fake-shell";
import { titled } from "../test-support/render-app";
import { renderInApp } from "../test-support/render-in-app";
import { PullRequestsSection } from "./PullRequestsSection";

it("should show a review's wait, checks, review state and pull request", async () => {
  seed(inReview());
  renderInApp(<PullRequestsSection tasks={[{ ...(await boardTask("sort-by-created-date")), waiting_for: "checks" }]} />);

  const row = screen.getByRole("listitem");
  expect(within(row).getByText("Review")).toBeInTheDocument();
  expect(within(row).getByRole("button", { name: titled(SORT) })).toBeInTheDocument();
  expect(within(row).getByText("watching for CI and review comments")).toBeInTheDocument();
  expect(within(row).getByText("✓ 2")).toBeInTheDocument();
  expect(within(row).getByText("1 running")).toBeInTheDocument();
  expect(within(row).getByText("no review yet")).toBeInTheDocument();
  expect(within(row).getByRole("link", { name: "PR ↗" })).toHaveAttribute("href", SORT_PULL_REQUEST);
  expect(screen.getByRole("region", { name: "Pull requests" })).toHaveTextContent("the factory watches CI and reviews · no agent slot used");
});

it("should show a merging task's wait", async () => {
  seed(merging());
  renderInApp(<PullRequestsSection tasks={[await boardTask("todo-stats")]} />);

  const row = screen.getByRole("listitem");
  expect(within(row).getByText("Merging")).toBeInTheDocument();
  expect(within(row).getByText("merges when CI is green")).toBeInTheDocument();
  expect(within(row).getByText("✓ 3")).toBeInTheDocument();
  expect(within(row).getByText("approved")).toBeInTheDocument();
});

it("should show no checks if the pull request was not read yet", async () => {
  seed(inReview());
  renderInApp(<PullRequestsSection tasks={[{ ...(await boardTask("sort-by-created-date")), pull_request_status: undefined }]} />);

  const row = screen.getByRole("listitem");
  expect([within(row).queryByText(/✓|running|failed/), within(row).queryByText("no review yet")]).toEqual([null, null]);
});

it("should open the pull request from its button", async () => {
  seed(inReview());
  const window = fakeDesktopWindow();
  renderInApp(<PullRequestsSection tasks={[await boardTask("sort-by-created-date")]} />);

  await userEvent.click(screen.getByRole("link", { name: "PR ↗" }));

  await waitFor(() => expect(window.opened).toEqual([SORT_PULL_REQUEST]));
});

it("should show the pull request button without its number", async () => {
  seed(inReview());
  renderInApp(<PullRequestsSection tasks={[{ ...(await boardTask("sort-by-created-date")), pull_request_url: "https://github.com/o/todo-cli/pull/48" }]} />);

  const link = screen.getByRole("link", { name: "PR ↗" });

  expect(link).toHaveAttribute("title", "Open the pull request on GitHub");
  expect([link.firstElementChild?.tagName, link.firstElementChild?.getAttribute("aria-hidden")]).toEqual(["svg", "true"]);
  expect(screen.getByRole("listitem")).not.toHaveTextContent("#48");
});

it("should show a pull request's cost before its time", async () => {
  seed(inReview());
  const updated = new Date(TEST_NOW.getTime() - 12 * 60_000 - 5_000).toISOString();
  renderInApp(<PullRequestsSection tasks={[{ ...(await boardTask("sort-by-created-date")), cost_usd: 25.24, updated_at: updated }]} />);

  expect(screen.getByRole("listitem")).toHaveTextContent(/\$25\.24.*12 m/);
});

const SORT = "A --sort created option on the list command.";
const SORT_PULL_REQUEST = "https://github.com/o/todo-cli/pull/14";

/** The test's board: todo-cli holding `tasks`, at `TEST_NOW`. */
function seed(...tasks: FakeTask[]): void {
  startNewFake({ projects: [aFakeProject(tasks)], clock: fakeClock(TEST_NOW) });
}

/** An open pull request in `review`, up to date, whose checks are as `results` say. */
function openPullRequest(review: PullRequestStatus["review"], results: PullRequestStatus["checks"][number]["result"][]): PullRequestStatus {
  return { state: "open", review, up_to_date: true, checks: results.map((result, index) => ({ name: `check-${index + 1}`, result })) };
}

/** `sort-by-created-date` in review, waiting for its checks: two passed, one running, no review yet. */
function inReview(): FakeTask {
  return aFakeTask({
    slug: "sort-by-created-date",
    description: SORT,
    phase: "review",
    pull_request_url: SORT_PULL_REQUEST,
    waiting_for: "checks",
    pull_request_status: openPullRequest("none", ["passed", "passed", "pending"]),
  });
}

/** `todo-stats` merging, approved, its three checks passed. */
function merging(): FakeTask {
  return aFakeTask({
    slug: "todo-stats",
    phase: "merging",
    pull_request_url: "https://github.com/o/todo-cli/pull/43",
    pull_request_status: openPullRequest("approved", ["passed", "passed", "passed"]),
  });
}
