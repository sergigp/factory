import js from "@eslint/js";
import reactHooks from "eslint-plugin-react-hooks";
import globals from "globals";
import tseslint from "typescript-eslint";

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
    // Vite's own config: `process` is untyped here (no @types/node), so type-aware rules only see `any`.
    files: ["vite.config.ts"],
    extends: [tseslint.configs.disableTypeChecked],
  },
);
