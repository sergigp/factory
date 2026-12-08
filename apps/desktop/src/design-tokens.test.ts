import { expect, it } from "vitest";
import css from "./App.css?raw";

const TOKEN_OR_HAIRLINE = /^(var\(--space-[\w-]+\)|0|auto|1px|2px)$/;

/** Whether a declaration draws by value what a token of the design library should. */
const BY_VALUE: readonly ((property: string, value: string) => boolean)[] = [
  (_, value) => /#[0-9a-f]{3,8}\b|\brgba?\(|\bhsla?\(/i.test(value),
  (property, value) => (property === "font-size" || property === "font") && /\d(px|rem|em|pt)\b/.test(value),
  (property, value) => property === "font-weight" && /^(\d+|bold|bolder|lighter)$/.test(value),
  (property, value) => property.endsWith("radius") && /\d(px|rem|em)\b/.test(value),
  (property, value) => property === "box-shadow" && !/^(none|var\(--shadow-[a-z]+\))$/.test(value),
  (property, value) => /^(padding|margin)(-[a-z-]+)?$|^(row-|column-)?gap$/.test(property) && !value.split(/\s+/).every((part) => TOKEN_OR_HAIRLINE.test(part)),
];

it("should draw every colour, size, weight, radius, shadow and spacing from the tokens", () => {
  const rules = Array.from(css.replace(/\/\*[\s\S]*?\*\//g, "").matchAll(/([^{}]+)\{([^{}]*)\}/g), ([, selector = "", body = ""]) => ({ selector: selector.trim(), body }));

  const byValue = rules
    .filter(({ selector }) => selector !== ":root")
    .flatMap(({ selector, body }) =>
      body
        .split(";")
        .map((declaration) => declaration.trim())
        .filter((declaration) => declaration !== "")
        .filter((declaration) => {
          const colon = declaration.indexOf(":");
          const property = declaration.slice(0, colon).trim();
          const value = declaration.slice(colon + 1).trim();
          return BY_VALUE.some((draws) => draws(property, value));
        })
        .map((declaration) => `${selector} { ${declaration} }`),
    );

  expect(rules.length).toBeGreaterThan(100);
  expect(byValue).toEqual([]);
});
