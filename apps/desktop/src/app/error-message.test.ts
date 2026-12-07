import { expect, it } from "vitest";
import { Refusal } from "../api/factory";
import { messageOf } from "./error-message";

it("should say an error by its message, and anything else as it is", () => {
  expect([messageOf(new Refusal("refused")), messageOf("text"), messageOf(42)]).toEqual(["refused", "text", "42"]);
});
