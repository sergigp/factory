import { expect, it } from "vitest";
import { connectToServer } from "./server-connection";

it("should talk to the server at its address", async () => {
  const asked: string[] = [];
  const send: typeof fetch = (input) => {
    asked.push(input instanceof Request ? input.url : String(input));
    return Promise.resolve(new Response("[]", { status: 200, headers: { "content-type": "application/json" } }));
  };

  const server = connectToServer("http://lab:7777", send);

  expect(await server.factory.board()).toEqual([]);
  expect(asked).toEqual(["http://lab:7777/api/v1/tasks"]);
});
