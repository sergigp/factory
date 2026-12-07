## Why

In the New task dialog, pasted screenshots go to a strip under the text box, so the description never says where an image belongs and agents get the images as a separate pile. A task should be written like a GitHub issue: markdown, each image inline where it was pasted.

## What Changes

- The New task dialog's description becomes a markdown editor: "Write" / "Preview" tabs, a toolbar (Heading, Bold, Italic, List, Code, Link) that wraps the selection or inserts at the cursor, and a GitHub-flavoured preview drawn like the plan viewer.
- Pasting, dropping or "Add images" inserts `![<stem>](<name>)` at the cursor (at the end when the box was never focused); images get file-safe unique names (`image.png`, `image-2.png`). The preview shows each image in place.
- The thumbnail strip stays as an overview of the images the text references: its × removes the image and its reference; an image whose reference was deleted is not attached.
- On add: add the task with the description minus its image references (so its name comes from its words, `see-board` not `see-board-image-image-png`; the whole description when it is only images), attach the referenced images in the order they appear, then edit the description back to the whole text, each reference naming the file the factory stored (`01-screenshot.png`), then plan for "Add and start planning". A refused edit leaves the dialog in its added state, as a refused image does.
- **BREAKING (UI)**: the "Short name" field is gone. When the derived name is taken, the dialog adds the task under the next free name (`<slug>-2`, `-3`, …) by itself.
- ⌘↵ (Ctrl+↵ off macOS) does "Add and start planning" (or "Start planning" in the added state); the footer says "⌘↵ adds and plans".
- "Copy into a new task" appends a reference line for each copied image its description does not reference, so those images are still attached; copied images drop the factory's number (`01-sketch.png` enters as `sketch.png`, stored again as `01-sketch.png`, not `01-01-sketch.png`); the copy is named from its words (plus `-2`… when taken), not after the cancelled task.
- No server, API or CLI change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-board`: the New task dialog (no Short name, name from the words only, next free name, ⌘↵), Picking images (pasting inserts a reference in the New task dialog), Images on a new task (inline references, attach order, description edited to stored names), and a new requirement for the markdown editor.
- `desktop-task-screen`: Copy a cancelled task (references appended for unreferenced images; named from its words; a taken name is not a dead end).
- `test-suites`: the refusals e2e scenario no longer covers a taken short name; it covers adding under the next free name.

## Complexity

**Level:** medium · one dialog, but cursor/selection editing, reference bookkeeping and a four-step add (add, attach, edit, plan) with retries on a taken name.

## Evidence

Screenshots of the New task dialog in the Write tab (with an inline image reference and the strip) and in the Preview tab (the image drawn in place); the added task as the factory stores it (`factory status`): a name with no image words, and a description whose references point at `01-…` names.

## Manual checks for the reviewer

- ⌘↵ and pasting a screenshot from the macOS clipboard in the Tauri window: the headless browser runs on Linux (Ctrl+↵) and pastes synthetic clipboard data, not the native window.
- Visual match with the design artboards "New task" and "New task · preview, image in place": visual judgement.
