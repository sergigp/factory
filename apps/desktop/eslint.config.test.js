// @vitest-environment node
// The lint rules that hold the app's conventions, under the real
// eslint.config.js: each catches a violation and lets the convention through.
// A rule that stops firing after an upgrade looks the same as a rule everybody
// follows, so this is where it shows. The code is linted as if it were the file
// named, so the rule's scope applies; nothing is written to disk.
import { ESLint } from "eslint";
import { describe, expect, it } from "vitest";

const eslint = new ESLint({ cwd: import.meta.dirname });

/** The messages of `rule` for `code` linted as the file at `filePath`. */
async function lint(rule, filePath, code) {
  const [result] = await eslint.lintText(code, { filePath });
  return result.messages.filter((message) => message.ruleId === rule).map((message) => message.message);
}

describe("screens reach the factory through its port", () => {
  const rule = "@typescript-eslint/no-restricted-imports";

  it("should report a screen that imports an adapter", async () => {
    const messages = await lint(rule, "src/board/Board.tsx", 'import { HttpFactory } from "../api/http-factory";\nvoid HttpFactory;\n');
    expect(messages).toEqual(["'../api/http-factory' import is restricted from being used by a pattern. Use the factory of the FactoryProvider (useFactory), or take it as a parameter."]);
  });

  it("should let a screen import the port's types", async () => {
    expect(await lint(rule, "src/board/Board.tsx", 'import type { Factory } from "../api/factory";\nexport type F = Factory;\n')).toEqual([]);
  });
});

describe("absence is undefined", () => {
  const rule = "no-restricted-syntax";

  it("should report a null outside the wire", async () => {
    expect(await lint(rule, "src/app/time.ts", "export const none: string | null = null;\n")).toHaveLength(2);
  });

  it("should let undefined through", async () => {
    expect(await lint(rule, "src/app/time.ts", "export const none: string | undefined = undefined;\n")).toEqual([]);
  });
});
