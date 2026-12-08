import { afterEach, expect, it, vi } from "vitest";
import { pickFactory } from "./current-factory";

afterEach(() => {
  vi.unstubAllGlobals();
});

it("should run on the fake if asked to", async () => {
  const picked = pickFactory("fake", "http://lab:7777");

  expect([picked.events, picked.fakeFactory === picked.factory]).toEqual([null, true]);
  expect((await picked.factory.board()).map((project) => project.name)).toEqual(["todo-cli", "yarrtube", "dotfiles"]);
});

it("should talk to the server at its address otherwise", async () => {
  const asked: string[] = [];
  vi.stubGlobal("fetch", (input: RequestInfo | URL) => {
    asked.push(input instanceof Request ? input.url : String(input));
    return Promise.resolve(new Response("[]", { status: 200, headers: { "content-type": "application/json" } }));
  });

  const picked = pickFactory(undefined, "http://lab:7777");

  expect(await picked.factory.board()).toEqual([]);
  expect([asked, picked.fakeFactory, picked.events === null]).toEqual([["http://lab:7777/api/v1/tasks"], null, false]);
});
