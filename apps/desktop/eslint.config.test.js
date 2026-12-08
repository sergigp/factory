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

describe("screens reach the shell through a context", () => {
  const rule = "no-restricted-imports";

  it("should report a screen that calls the system's opener or the settings itself", async () => {
    const opener = await lint(rule, "src/task/PullRequestCard.tsx", 'import { openOutside } from "../app/open-outside";\nvoid openOutside;\n');
    const settings = await lint(rule, "src/dialogs/SettingsDialog.tsx", 'import { readSettings } from "../api/settings";\nvoid readSettings;\n');
    expect([...opener, ...settings]).toHaveLength(2);
  });

  it("should let a screen import the shell's types and pure helpers", async () => {
    const code = 'import { planFilePath } from "../app/open-outside";\nimport type { Settings } from "../api/settings";\nimport type { NotificationTarget } from "../api/system-notifications";\nexport type T = [Settings, NotificationTarget];\nvoid planFilePath;\n';
    expect(await lint(rule, "src/task/PlanDocument.tsx", code)).toEqual([]);
  });

  it("should let the composition root and the shell itself call the system", async () => {
    expect(await lint(rule, "src/main.tsx", 'import { readSettings } from "./api/settings";\nvoid readSettings;\n')).toEqual([]);
    expect(await lint(rule, "src/app/open-outside.ts", 'import { readSettings } from "../api/settings";\nvoid readSettings;\n')).toEqual([]);
  });
});

describe("tests act as the user", () => {
  const rule = "no-restricted-properties";

  it("should report a test that clicks or types with fireEvent", async () => {
    const code = 'import { fireEvent, screen } from "@testing-library/react";\nfireEvent.click(screen.getByRole("button"));\nfireEvent.change(screen.getByRole("textbox"), { target: { value: "x" } });\n';
    expect(await lint(rule, "src/task/RequestDocument.test.tsx", code)).toHaveLength(2);
  });

  it("should let userEvent and the events it cannot fire through", async () => {
    const code = 'import { fireEvent, screen } from "@testing-library/react";\nimport userEvent from "@testing-library/user-event";\nconst user = userEvent.setup();\nawait user.click(screen.getByRole("button"));\nfireEvent.drop(screen.getByRole("list"));\nfireEvent.paste(screen.getByRole("textbox"));\n';
    expect(await lint(rule, "src/task/RequestDocument.test.tsx", code)).toEqual([]);
  });
});
