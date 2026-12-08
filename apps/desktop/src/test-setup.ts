import "@testing-library/jest-dom/vitest";
import { clearMocks } from "@tauri-apps/api/mocks";
import { cleanup } from "@testing-library/react";
import { afterEach, beforeEach } from "vitest";
import { forgetApprovals } from "./app/use-approval";
import { startNewFake } from "./test-support/fake-board";

/** A test file that runs in Node (`// @vitest-environment node`, as the
 * contract suite against a real server does) has no DOM to set up. */
if (typeof window !== "undefined") {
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
    forgetApprovals();
    localStorage.clear();
  });

  afterEach(() => {
    cleanup();
    clearMocks();
    delete (globalThis as { isTauri?: boolean }).isTauri;
  });
}
