import { render } from "@testing-library/react";
import { expect, it } from "vitest";
import { InlineCode } from "./InlineCode";

const codes = (text: string) => [...render(<InlineCode text={text} />).container.querySelectorAll("code")].map((code) => code.textContent);

it("should show each backquoted part as code, and a backquote left open as it is", () => {
  expect([codes("Add `--json` to `list`"), codes("a `b` c `d"), codes("plain")]).toEqual([["--json", "list"], ["b"], []]);
});
