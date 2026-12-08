import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { AUTOSAVE_AFTER_MS, useAutosave } from "./use-autosave";

/** The save waits on a timer of its own: the test runs it. */
beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

/** A save that goes through, and the texts it was given, in order. */
function saving(): ((text: string) => Promise<boolean>) & { saved: string[] } {
  const saved: string[] = [];
  return Object.assign((text: string) => {
    saved.push(text);
    return Promise.resolve(true);
  }, { saved });
}

it("should save once after the pause", async () => {
  const save = saving();
  const { result } = renderHook(() => useAutosave("old", save));

  act(() => result.current.type("new"));
  await act(() => vi.advanceTimersByTimeAsync(AUTOSAVE_AFTER_MS - 1));
  act(() => result.current.type("newer"));
  await act(() => vi.advanceTimersByTimeAsync(AUTOSAVE_AFTER_MS));

  expect([save.saved, result.current.state]).toEqual([["newer"], "saved"]);
});

it("should save on unmount", () => {
  const save = saving();
  const { result, unmount } = renderHook(() => useAutosave("old", save));

  act(() => result.current.type("new"));
  unmount();

  expect(save.saved).toEqual(["new"]);
});

it("should not save blank or unchanged text", async () => {
  const save = saving();
  const { result } = renderHook(() => useAutosave("old", save));

  act(() => result.current.type("  "));
  await act(() => vi.advanceTimersByTimeAsync(AUTOSAVE_AFTER_MS));
  const blank = result.current.state;
  act(() => result.current.type("old"));
  await act(() => vi.advanceTimersByTimeAsync(AUTOSAVE_AFTER_MS));

  expect([save.saved, blank, result.current.state]).toEqual([[], "unsaved", "saved"]);
});

it("should not send its own text back over a description changed elsewhere", async () => {
  const save = saving();
  const { result, rerender, unmount } = renderHook(({ saved }) => useAutosave(saved, save), {
    initialProps: { saved: "old" },
  });

  act(() => result.current.type("mine"));
  await act(() => vi.advanceTimersByTimeAsync(AUTOSAVE_AFTER_MS));
  rerender({ saved: "mine" });
  rerender({ saved: "theirs" });
  const shown = result.current.text;
  unmount();

  expect([save.saved, shown]).toEqual([["mine"], "theirs"]);
});
