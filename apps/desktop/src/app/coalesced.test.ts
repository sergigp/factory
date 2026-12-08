import { expect, it } from "vitest";
import { coalesced } from "./coalesced";

it("should run once more if asked while it runs", async () => {
  const finish: (() => void)[] = [];
  const run = coalesced(() => new Promise<void>((resolve) => finish.push(resolve)));

  run();
  run();
  run();
  const whileRunning = finish.length;
  finish[0]?.();
  await Promise.resolve();
  await Promise.resolve();

  expect([whileRunning, finish.length]).toEqual([1, 2]);
});

it("should run again if its last run failed", async () => {
  const runs: number[] = [];
  const run = coalesced(() => {
    runs.push(runs.length);
    return Promise.reject(new Error("no answer"));
  });

  run();
  await Promise.resolve();
  await Promise.resolve();
  run();

  expect(runs).toEqual([0, 1]);
});
