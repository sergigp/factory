import "@testing-library/jest-dom/vitest";
import { clearMocks } from "@tauri-apps/api/mocks";
import { cleanup, configure } from "@testing-library/react";
import { afterEach, beforeEach, vi } from "vitest";
import { forgetApprovals } from "./app/useApproval";
import { startNewFake } from "./test-support/fake-board";
import { resetFakeMermaid } from "./test-support/fake-mermaid";

/** jsdom cannot lay out a diagram: the tests draw with a stand-in for `mermaid`. */
vi.mock("mermaid", async () => ({ default: (await import("./test-support/fake-mermaid")).fakeMermaid }));

/** The fake answers after 150 ms, which a busy machine can stretch past
 * the default second of `findBy…` and `waitFor`. */
configure({ asyncUtilTimeout: 3000 });

/** jsdom has no modal dialogs (jsdom/jsdom#3294). Opened, a dialog shows its
 * content, as in a browser; nothing else of the top layer is needed. */
if (!HTMLDialogElement.prototype.showModal) {
  HTMLDialogElement.prototype.showModal = function (this: HTMLDialogElement) {
    this.setAttribute("open", "");
  };
}
if (!HTMLDialogElement.prototype.close) {
  HTMLDialogElement.prototype.close = function (this: HTMLDialogElement) {
    this.removeAttribute("open");
  };
}

/** jsdom cannot make a URL for a blob: an image's thumbnail gets one that
 * names it, and giving it back does nothing. */
let blobUrls = 0;
URL.createObjectURL = () => `blob:test/${(blobUrls += 1)}`;
URL.revokeObjectURL = () => {};

/** Each test starts on a new fake's sample board, with nothing refused,
 * outside the desktop app's window and with no settings saved. */
beforeEach(() => {
  startNewFake();
  resetFakeMermaid();
  forgetApprovals();
  localStorage.clear();
});

afterEach(() => {
  cleanup();
  clearMocks();
  delete (globalThis as { isTauri?: boolean }).isTauri;
});
