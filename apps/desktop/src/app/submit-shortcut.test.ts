import { expect, it } from "vitest";
import { isMacPlatform, isSubmitShortcut, submitShortcutLabel } from "./submit-shortcut";

it("should use Cmd on macOS and Ctrl elsewhere", () => {
  const presses = [
    { key: "Enter", metaKey: true, ctrlKey: false },
    { key: "Enter", metaKey: false, ctrlKey: true },
    { key: "Enter", metaKey: false, ctrlKey: false },
  ];

  const platforms = ["MacIntel", "Linux x86_64"].map((platform) => {
    const mac = isMacPlatform(platform);
    return [submitShortcutLabel(mac), presses.map((press) => isSubmitShortcut(press, mac))];
  });

  expect(platforms).toEqual([
    ["⌘↵", [true, false, false]],
    ["Ctrl+↵", [false, true, false]],
  ]);
});
