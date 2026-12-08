import { act, renderHook } from "@testing-library/react";
import type { ReactNode } from "react";
import { expect, it } from "vitest";
import { Refusal, type Task } from "../api/factory";
import { startNewFake, TEST_NOW, theFake } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { aFakeProject } from "../test-support/fake-project-builder";
import { aFakeTask } from "../test-support/fake-task-builder";
import { withFactory } from "../test-support/render-with-factory";
import { AppContext, type AppActions, type RefusalNotice } from "./app-context";
import { refusalNotice } from "./refusal-notice";
import { approveLabel, useApproval } from "./use-approval";

const APPROVED = "Approved. The factory merges it at its next check of the pull request, within a minute.";

it("should approve the task and say when the factory merges it", async () => {
  const task = onReviewOf("add-due-dates");
  const { result, said } = renderApproval(task);
  const before = result.current.state;

  await act(() => result.current.approve());

  expect([before, result.current.state, said]).toEqual(["idle", "sent", { notices: [APPROVED], refusals: [] }]);
  expect(theFake().calls()).toEqual([{ verb: "approve", args: ["todo-cli", "add-due-dates"] }]);
});

it("should say the approval is being sent until the factory answers", async () => {
  const task = onReviewOf("add-due-dates");
  theFake().hold("approve");
  const { result } = renderApproval(task);

  let approving: Promise<void> = Promise.resolve();
  act(() => {
    approving = result.current.approve();
  });
  const sending = result.current.state;
  await act(async () => {
    theFake().release("approve");
    await approving;
  });

  expect([sending, result.current.state]).toEqual(["sending", "sent"]);
});

it("should fail to approve and offer it again if the factory refuses", async () => {
  const task = onReviewOf("add-due-dates");
  theFake().refuse("approve", new Refusal("cannot approve a task in building"));
  const { result, said } = renderApproval(task);

  await act(() => result.current.approve());

  expect([result.current.state, said]).toEqual(["idle", { notices: [], refusals: [refusalNotice(new Refusal("cannot approve a task in building"))] }]);
});

it("should send an approval once however often asked", async () => {
  const task = onReviewOf("add-due-dates");
  theFake().hold("approve");
  const { result } = renderApproval(task);

  let approving: Promise<void> = Promise.resolve();
  act(() => {
    approving = result.current.approve();
    void result.current.approve();
  });
  await act(async () => {
    theFake().release("approve");
    await approving;
  });
  await act(() => result.current.approve());

  expect(theFake().calls()).toEqual([{ verb: "approve", args: ["todo-cli", "add-due-dates"] }]);
});

it("should share the approval of a task between everything showing it", async () => {
  const task = onReviewOf("add-due-dates");
  const { result } = renderHook(() => [useApproval(task), useApproval(task)] as const, { wrapper: inApp().wrapper });

  await act(() => result.current[0].approve());

  expect(result.current.map((approval) => approval.state)).toEqual(["sent", "sent"]);
});

it("should offer to approve a task again once it changed", async () => {
  const task = onReviewOf("add-due-dates");
  const { result, rerender } = renderApproval(task);
  await act(() => result.current.approve());

  rerender({ task: { ...task, updated_at: "2026-12-09T11:30:00.000Z" } });

  expect(result.current.state).toEqual("idle");
});

it("should keep the approval of each task apart", async () => {
  const task = onReviewOf("add-due-dates");
  const { result, rerender } = renderApproval(task);
  await act(() => result.current.approve());

  rerender({ task: { ...task, slug: "priority-levels" } });

  expect(result.current.state).toEqual("idle");
});

it("should label the approve button by what happened to the approval", () => {
  expect((["idle", "sending", "sent"] as const).map((state) => approveLabel(state, "Approve and merge"))).toEqual(["Approve and merge", "Approving…", "Approved, merging soon"]);
});

/** Starts the test on todo-cli holding the task `slug`, in review waiting for approval; the task as the board shows it. */
function onReviewOf(slug: string): Task {
  const fake = aFakeTask({ slug, phase: "review", waiting_for: "approval", pull_request_url: "https://github.com/me/todo-cli/pull/7" });
  startNewFake({ projects: [aFakeProject([fake])], clock: fakeClock(TEST_NOW) });
  return fake.task;
}

/** The approval of `task` (a rerender changes it), in an app that writes down what it is told to say. */
function renderApproval(task: Task) {
  const { wrapper, said } = inApp();
  return { ...renderHook(({ task: shown }: { task: Task }) => useApproval(shown), { initialProps: { task }, wrapper }), said };
}

/** An app on todo-cli, on the test's fake, that makes the moves it is
 * handed and writes down what it says: notices and refusals, in order. */
function inApp(): { wrapper: (props: { children: ReactNode }) => ReactNode; said: { notices: string[]; refusals: RefusalNotice[] } } {
  const said = { notices: [] as string[], refusals: [] as RefusalNotice[] };
  const app: AppActions = {
    project: "todo-cli",
    go: () => undefined,
    show: () => undefined,
    act: async (move) => {
      try {
        await move();
        return true;
      } catch (error) {
        said.refusals.push(refusalNotice(error));
        return false;
      }
    },
    notify: (text) => said.notices.push(text),
    refusal: undefined,
    dismissRefusal: () => undefined,
    notice: undefined,
  };
  const OnFactory = withFactory();
  return {
    wrapper: ({ children }) => (
      <OnFactory>
        <AppContext.Provider value={app}>{children}</AppContext.Provider>
      </OnFactory>
    ),
    said,
  };
}
