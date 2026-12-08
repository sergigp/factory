import js from "@eslint/js";
import reactHooks from "eslint-plugin-react-hooks";
import globals from "globals";
import tseslint from "typescript-eslint";

/** Where `null` is spoken: the server's JSON and the adapters that read it
 * (the desktop shell's notifications carry JSON too), and the tests. */
const NULL_ALLOWED = [
  "src/api/wire/**",
  "src/api/http-factory.ts",
  "src/api/server-events.ts",
  "src/api/system-notifications.ts",
  "src/**/*.test.{ts,tsx}",
  "src/test-setup.ts",
];
const NULL_TYPE = { selector: "TSNullKeyword", message: "Use `undefined` (or an optional field) for absence; `null` belongs to src/api/wire." };
/** A `null` literal, but those `allowed` and the `null` of `JSON.stringify(value, null, indent)`. */
const nullLiteral = (allowed) => ({
  selector: `Literal[raw='null']:not(CallExpression[callee.property.name='stringify'] > Literal)${allowed}`,
  message: "Use `undefined` for absence; turn a DOM or JSON `null` into `undefined` where it is read (`?? undefined`).",
});

export default tseslint.config(
  { ignores: ["dist", "coverage", "src-tauri"] },
  {
    files: ["**/*.{ts,tsx}"],
    extends: [js.configs.recommended, ...tseslint.configs.recommendedTypeChecked, reactHooks.configs.flat.recommended],
    languageOptions: {
      globals: globals.browser,
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      "@typescript-eslint/switch-exhaustiveness-check": "error",
    },
  },
  {
    // The screens talk to the `Factory` port they are given (`useFactory`),
    // never to an adapter: the composition root (`main.tsx`) picks it, and
    // the tests pick theirs. Types only, such as the `ServerEvents` port,
    // are fine.
    files: ["src/**/*.{ts,tsx}"],
    ignores: ["src/api/**", "src/main.tsx", "src/test-support/**", "src/test-setup.ts", "src/**/*.test.{ts,tsx}"],
    rules: {
      "@typescript-eslint/no-restricted-imports": [
        "error",
        {
          patterns: [
            {
              regex: "(^|/)api/(http-factory|fake-factory|fake-task|fake-seed|server-events|server-connection)$",
              allowTypeImports: true,
              message: "Use the factory of the FactoryProvider (useFactory), or take it as a parameter.",
            },
          ],
        },
      ],
    },
  },
  {
    // The screens reach the platform (the system's opener, the settings in
    // localStorage, the system's notifications) the way they reach the
    // factory and the clock: through what the composition root provides
    // (a context, like `useClock`), never by calling the shell themselves.
    // Their types and pure helpers stay importable. A separate rule from the
    // adapters' one above, so each keeps its own options.
    // Convention: src/app/clock-context.tsx. Its baseline is
    // eslint-suppressions.json, which only shrinks (an unused suppression
    // fails the lint: drop it with `npx eslint --prune-suppressions`).
    files: ["src/**/*.{ts,tsx}"],
    ignores: ["src/api/**", "src/app/open-outside.ts", "src/main.tsx", "src/test-support/**", "src/test-setup.ts", "src/**/*.test.{ts,tsx}"],
    rules: {
      "no-restricted-imports": [
        "error",
        {
          patterns: [
            {
              regex: "(^|/)app/open-outside$",
              importNames: ["openOutside", "openInEditor"],
              message: "Take the shell from a context the composition root provides (as useClock does in src/app/clock-context.tsx), not from the module that calls the system.",
            },
            {
              regex: "(^|/)api/(settings|system-notifications)$",
              allowImportNames: ["Settings", "SettingsStorage", "Surroundings", "LOCAL_SERVER", "NotificationTarget", "SystemNotification", "SystemNotifications"],
              message: "Take the shell from a context the composition root provides (as useClock does in src/app/clock-context.tsx), not from the module that reads localStorage, the window or the system.",
            },
          ],
        },
      ],
    },
  },
  {
    // The port and its adapters depend only on `api/` and `shared/`, never
    // on the app or its screens. A test may still speak the app's language
    // (the demo seed is checked against the board's needs).
    files: ["src/api/**/*.{ts,tsx}"],
    ignores: ["src/api/**/*.test.{ts,tsx}"],
    rules: {
      "@typescript-eslint/no-restricted-imports": [
        "error",
        {
          patterns: [
            {
              regex: "^(\\.\\./)+(app|board|task|dialogs|archive|ui|test-support|App|main)(/|\\.tsx?$|$)",
              message: "src/api may import only from src/api and src/shared.",
            },
          ],
        },
      ],
    },
  },
  {
    // What every folder shares depends on nothing of the app's.
    files: ["src/shared/**/*.{ts,tsx}"],
    rules: {
      "@typescript-eslint/no-restricted-imports": [
        "error",
        {
          patterns: [{ regex: "^\\.\\./", message: "src/shared may import only from src/shared." }],
        },
      ],
    },
  },
  {
    // Absence is `undefined`, never `null`. Null stays at the HTTP boundary:
    // the server's JSON shapes (`api/wire/`) and the adapters that read them.
    // React's own APIs keep theirs: a component returns `null` to render
    // nothing, and a DOM ref starts as `useRef<T>(null)`.
    files: ["src/**/*.tsx"],
    ignores: NULL_ALLOWED,
    rules: {
      "no-restricted-syntax": [
        "error",
        NULL_TYPE,
        nullLiteral(":not(ReturnStatement > Literal):not(CallExpression[callee.name='useRef'] > Literal)"),
      ],
    },
  },
  {
    // No component here: every function returns `undefined` for nothing.
    files: ["src/**/*.ts"],
    ignores: NULL_ALLOWED,
    rules: {
      "no-restricted-syntax": ["error", NULL_TYPE, nullLiteral("")],
    },
  },
  {
    // A test acts as the user does: `userEvent` clicks, types and presses
    // keys, with the events a browser fires around them. `fireEvent` stays
    // for what userEvent cannot do: drag, drop, paste, scroll.
    // Convention: src/board/QueueSection.test.tsx. Its baseline is
    // eslint-suppressions.json, which only shrinks.
    files: ["src/**/*.test.{ts,tsx}"],
    rules: {
      "no-restricted-properties": [
        "error",
        ...["click", "dblClick", "change", "input", "keyDown", "keyUp", "keyPress", "mouseOver", "mouseEnter", "mouseLeave", "mouseOut"].map((property) => ({
          object: "fireEvent",
          property,
          message: "Act as the user with `const user = userEvent.setup()` and `await user.click(…)`, `user.type(…)`, `user.keyboard(…)` or `user.hover(…)`. Convention: src/board/QueueSection.test.tsx.",
        })),
      ],
    },
  },
  {
    // Vite's own config: `process` is untyped here (no @types/node), so type-aware rules only see `any`.
    files: ["vite.config.ts"],
    extends: [tseslint.configs.disableTypeChecked],
  },
);
