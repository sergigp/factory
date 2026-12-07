## Review

- The New task dialog becomes a markdown editor whose images live inline: paste a screenshot into "See the board:" and the text gains `![image](image.png)` there; on "Add" the task is named `see-board`, stored with `![image](01-image.png)` and `01-image.png` attached.
- Decided (Q1): a taken derived name is retried by the dialog as `<slug>-2` … `<slug>-20` (slug read from the factory's `already-exists` refusal), not shown as a refusal and not a Short name field that reappears.
- Decided (Q2): the task is added with the description minus its image references (whole description when nothing else is left), so the name comes from its words; the follow-up `edit` writes the references back pointing at the stored `NN-` names. Not names with image words in them. So a copy is named from its words (plus `-2`… when taken), not `<cancelled name>-2`.
- Decided (Q3): a copied image enters the dialog without the factory's number (`01-sketch.png` → `sketch.png`), its references rewritten to match, so the copy stores `01-sketch.png`, not `01-01-sketch.png`.
- Images are renamed file-safe on entry (`My Mockup (v2).JPEG` → `my-mockup-v2.jpg`), not kept as given: a name with spaces or parentheses breaks the markdown link.
- The dialog keeps every image it took; the text decides which are shown and attached (first reference order), so retyping a deleted reference brings its image back.
- `ImageDrop` hands taken files to `onAdd` and removals to `onRemove` instead of `onChange(list)`, so the dialog can write references; the other three forms keep their behaviour.
- Changed public types: `Factory.attach` returns `Attachment`; `attachImages` returns `Attachment[]`; `PlanMarkdown` takes `images`. New: `MarkdownEditor`, `EditedText`, `MarkdownFormat`.
- Storage, server API, CLI: none. The desktop app now reads the `POST …/attachments` reply it ignored.
- Out of scope: the task page's description, autosave, drafts, renaming a task, removing images after the add.
- Assumed: label stays "What do you want?" (tests and e2e rely on it), not the artboard's "…to build?"; alt text is the stem; each reference on its own line; a refused image skips the edit (the stored description keeps no image reference); with no image attached there is no edit; copied tasks get a reference line appended per unreferenced image; toolbar edits go through React state (native undo may not cover them); macOS is told by `navigator.platform`/`userAgent` containing "Mac"; a preview reference to an unknown name shows its alt text.
- Risks: the title agent runs twice on an add with images (add, then edit); a taken-name retry depends on the refusal message `task '<slug>' already exists`.
- Decided while building: ⌘↵ is heard on the window, not the form, because a button disabled while working drops focus out of the dialog.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Types & Signatures

```ts
// apps/desktop/src/api/factory.ts
export interface Factory {
  /** Attaches an image to a task that waits on a human; answers what the factory stored. */
  attach(project: string, slug: string, image: File): Promise<Attachment>;
  // …unchanged
}
```

```ts
// apps/desktop/src/app/moves.ts
/** Adds the task under its derived name, or the next free `<name>-<n>` when taken. */
export function addTask(project: string, description: string): Promise<Task>;
/** Attaches each image in order, stopping at the first refusal; answers what was stored. */
export function attachImages(project: string, slug: string, images: readonly File[]): Promise<Attachment[]>;
export function editDescription(project: string, slug: string, description: string): Promise<void>;
```

```ts
// apps/desktop/src/app/task-slugs.ts
/** Most names tried after the derived one is taken. */
export const MAX_SUFFIX = 20;
/** The name a refusal says is taken (`already-exists`), or undefined. */
export function takenSlug(error: unknown): string | undefined;
/** `<slug>-<n>`, whole words dropped from the slug's end to stay within 50 characters. */
export function slugWithSuffix(slug: string, n: number): string;
```

```ts
// apps/desktop/src/app/submit-shortcut.ts
export function isMacPlatform(platform: string): boolean;
/** "⌘↵" on macOS, "Ctrl+↵" elsewhere. */
export function submitShortcutLabel(mac: boolean): string;
export function isSubmitShortcut(event: { key: string; metaKey: boolean; ctrlKey: boolean }, mac: boolean): boolean;
```

```ts
// apps/desktop/src/dialogs/edited-text.ts
/** A text box's value and selection; start === end is a cursor. */
export interface EditedText {
  readonly text: string;
  readonly start: number;
  readonly end: number;
}
```

```ts
// apps/desktop/src/dialogs/markdown-format.ts
export type MarkdownFormat = "heading" | "bold" | "italic" | "list" | "code" | "link";
export function formatSelection(edited: EditedText, format: MarkdownFormat): EditedText;
```

```ts
// apps/desktop/src/dialogs/description-images.ts
/** A file-safe name for `file`, unique among `taken`: `<stem>[-n].<ext by media type>`. */
export function imageName(file: File, taken: readonly string[]): string;
/** `file` renamed (same bytes and type). */
export function renamed(file: File, name: string): File;
/** `![<stem>](<name>)` per name, each on a line of its own, at the cursor; cursor after them. */
export function insertReferences(edited: EditedText, names: readonly string[]): EditedText;
/** The images the text references, once each, in order of first reference. */
export function referencedImages(text: string, images: readonly File[]): File[];
/** The text without any reference to `name`, nor the lines that leaves blank. */
export function withoutReferences(text: string, name: string): string;
/** Each `(<dialog name>)` of an image reference replaced by the stored name. */
export function withStoredNames(text: string, stored: ReadonlyMap<string, string>): string;
/** The text with a reference line appended for each name it does not reference. */
export function withMissingReferences(text: string, names: readonly string[]): string;
/** `name` without the number the factory puts in front of a stored attachment (`01-sketch.png` → `sketch.png`); unchanged without one. */
export function withoutStoredNumber(name: string): string;
/** The text to add a task with: no reference to `names`, nor the lines that leaves blank; the whole text when nothing else is left. */
export function textForNaming(text: string, names: readonly string[]): string;
```

```tsx
// apps/desktop/src/dialogs/MarkdownEditor.tsx
/** Write/Preview tabs, toolbar, text box and the strip of referenced images. */
export function MarkdownEditor(props: {
  id: string;
  value: string;
  images: readonly File[];
  locked: boolean;
  hint: string;
  onChange(value: string, images: readonly File[]): void;
}): JSX.Element;
```

```tsx
// apps/desktop/src/app/ImageDrop.tsx
export function ImageDrop(props: {
  images: readonly File[];
  onAdd(images: File[]): void;
  onRemove(image: File): void;
  disabled?: boolean;
  hint?: string;
  children: ReactNode;
}): JSX.Element;
```

```tsx
// apps/desktop/src/task/PlanMarkdown.tsx
/** `images`: references to these names are drawn as the image. */
export function PlanMarkdown(props: { markdown: string; images?: readonly File[] }): JSX.Element;
```

```tsx
// apps/desktop/src/dialogs/NewTaskDialog.tsx
type Missed = "planning" | "images" | "references";
export function NewTaskDialog(props: { copy?: { description: string; images: File[] }; onClose(): void }): JSX.Element;
```

## Call Stack

Take images (paste, drop, "Add images"):
1. `ImageDrop.onAdd(files)` → `MarkdownEditor` reads the cursor (`EditedText` from the textarea; end of text when never focused)
2. → `imageName(file, names of props.images)` + `renamed(file, name)` per file
3. → `insertReferences(edited, names)` → `onChange(text, [...images, ...renamedFiles])`, then sets the textarea selection to the returned cursor
4. Strip: `referencedImages(value, images)` → `ImageDrop.images`; `onRemove(image)` → `onChange(withoutReferences(value, image.name), images without it)`

Toolbar: button → `formatSelection(edited, format)` → `onChange(text, images)` → textarea selection set.

Preview: `PlanMarkdown({ markdown: value, images })` → `img` override: name in `images` → `<img src={useObjectUrl(file)} alt>`.

Add (`add(start)` in `NewTaskDialog`):
1. `referenced = referencedImages(description, images)`; `addTask(project, textForNaming(description, referenced names))` → `factory.add(project, text, null)`; on `takenSlug(error)` = `s`: `factory.add(project, text, slugWithSuffix(s, n))` for n = 2…`MAX_SUFFIX`, again only while refused as taken
2. `attachImages(project, task.slug, referenced)` → `factory.attach` per image → `Attachment[]`; refused → added state `images`
3. when any attached: `editDescription(project, task.slug, withStoredNames(description, Map(dialog name → attachment.name)))` → `factory.edit`; refused → added state `references`
4. `start` → `startPlanning(project, task.slug)`; refused → added state `planning`

Keyboard: window `keydown` while the dialog is open → `isSubmitShortcut(event, mac)` → `form.requestSubmit()` → add-and-plan, or `plan(added.task)` in the added state.

Copy: `NewTaskDialog` initial state → per copied image `imageName(renamed(file, withoutStoredNumber(file.name)), taken)` + `renamed` → `withStoredNames(copy.description, Map(stored name → dialog name))` → `withMissingReferences(that, names)`.

## Test Plan

### 1. Through the entry point

Writing markdown (`apps/desktop/src/dialogs/NewTaskDialog.test.tsx`)
- `it("should not ask for a short name")`: no "Short name" field; footer reads "Ctrl+↵ adds and plans" (jsdom is not macOS).
- `it("should bold the selected text")`: "Make it fast", select "fast", click "Bold" → value "Make it **fast**".
- `it("should preview the description as markdown with its images in place")`: "## Why", text, a pasted image; "Preview" → heading "Why", the image (`img` named by its stem) after the text; toolbar buttons disabled.
- `it("should say there is nothing to preview if the description is blank")`.

Images inline (`NewTaskDialog.test.tsx`)
- `it("should write a pasted image into the description at the cursor")`: "See the board:\n" then paste `image.png` → value "See the board:\n![image](image.png)\n"; thumbnail "image.png".
- `it("should give a second image of the same name a name of its own")`: paste `image.png` twice → references `image.png`, `image-2.png`; two thumbnails.
- `it("should write a dropped image into the description")`: drop `My Mockup (v2).JPEG` → `![my-mockup-v2](my-mockup-v2.jpg)`.
- `it("should write an image picked with Add images at the end if the description was never focused")`.
- `it("should take an image and its reference out when removed")`: "Remove bug.png" → reference and its line gone, thumbnail gone.
- `it("should not show or attach an image whose reference was deleted")`: delete the reference text, add → thumbnail gone; task has no attachment.
- `it("should say why a file is not taken")` (kept): `notes.pdf` → message, text unchanged.

Adding with images (`NewTaskDialog.test.tsx`)
- `it("should add a task to the backlog")` (kept, no short name): added as derived slug, no attachment, description as typed (no edit recorded).
- `it("should add a task and start planning it")` (replaces "…under its short name…").
- `it("should attach images in the order the description references them and point the description at them")`: `mockup.png` referenced before `bug.png` → attachments `01-mockup.png`, `02-bug.png`; stored description references `(01-mockup.png)` then `(02-bug.png)`; dialog closed.
- `it("should name the task from its words, not its images")`: "See the board:\n" + pasted `image.png`, "Add to backlog" → task `see-board`; its description "See the board:\n![image](01-image.png)".
- `it("should name the task from its images if the description has nothing else")`: only a pasted `image.png` → task `imageimagepng` (the fake's derivation of `![image](image.png)`), `01-image.png` attached, description `![image](01-image.png)`.
- `it("should keep the task added and not plan it if an image is refused")` (kept): description not edited, stored without image references.
- `it("should keep the task added and not plan it if its description cannot be edited")`: fake refuses `edit` → alert, "Added to the backlog as <slug>. Its description does not point at its images.", "Start planning" offered, task in backlog with its images.
- `it("should keep the dialog busy while the task is added")` (kept).

Taken names (`NewTaskDialog.test.tsx`)
- `it("should add the task under the next free name if its name is taken")`: "Add due dates" with `add-due-dates` seeded → task `add-due-dates-2`, no alert.
- `it("should add the task under the next name still free")`: `add-due-dates`, `add-due-dates-2` exist → `add-due-dates-3`.
- `it("should fail to add if the factory refuses it for another reason, in its words")`: fake refuses `add` with a plain `Refusal` → alert with its message; one add request only.

Keyboard (`NewTaskDialog.test.tsx`)
- `it("should add and start planning on Ctrl+Enter")`.
- `it("should not add on Ctrl+Enter if the description is blank")`.
- `it("should start planning the task added, not add it again, on Ctrl+Enter")` (replaces "…on Enter").
- Kept unchanged: offer to add only once there is a description; planning refused after add; only start planning the task added when asked again; stay added if refused again; close and keep the task after planning was refused; keep the dialog busy while planning the task added starts; close without adding; close on Escape; close on a click outside.

Copying a cancelled task (`apps/desktop/src/task/TaskAside.test.tsx`)
- `it("should copy a cancelled task into a new task with its images")` (replaces "should copy a cancelled task into a new task"): `archive-done-todos` (described `ARCHIVE`) with `01-sketch.png`; dialog value is `ARCHIVE`, a blank line and `![sketch](sketch.png)`, thumbnail "Remove sketch.png"; "Add to backlog" unchanged → task `move-finished-todos-out-main-list` (its words, not `archive-done-todos-2`) with attachments `[01-sketch.png]` (`image/png`) and description `ARCHIVE\n\n![sketch](01-sketch.png)`.
- `it("should copy a cancelled task under the next free name if its words name a task that exists")`: a task already named `move-finished-todos-out-main-list` → copy added as `move-finished-todos-out-main-list-2`.
- `it("should copy a cancelled task without appending references it already has")`: description `ARCHIVE\n![the sketch](01-sketch.png)` → dialog value `ARCHIVE\n![the sketch](sketch.png)`, thumbnail "Remove sketch.png".
- `it("should copy two images of the same name under names of their own")`: `01-image.png`, `02-image.png` → thumbnails "Remove image.png", "Remove image-2.png"; value ends `![image](image.png)\n![image-2](image-2.png)`.
- `it("should copy a cancelled task without the images it cannot read")` (changed): thumbnail "Remove two.png", none for `one.png`.

### 2. Real adapters

HTTP factory (`apps/desktop/src/api/http-factory.test.ts`)
- `it("should attach an image and answer what the factory stored")`: `POST …/attachments?name=bug.png` with the bytes → resolves to the reply `{name, media_type, bytes, path}`.

### 3. Below the entry point

`apps/desktop/src/dialogs/description-images.test.ts` (supports Images inline, Adding with images, Copying)
- `it("should name an image file-safe by its media type")`: `My Mockup (v2).JPEG`/`image/jpeg` → `my-mockup-v2.jpg`; `!!!.png` → `image.png`; 60-char stem cut to 40.
- `it("should number a name already taken")`: `image.png` with `image.png`, `image-2.png` taken → `image-3.png`.
- `it("should insert references on lines of their own at the cursor")`: mid-line, line start, empty text, two names.
- `it("should list referenced images once in order of first reference")`: unknown names and duplicates ignored.
- `it("should remove every reference to an image and the lines left blank")`.
- `it("should point references at stored names and keep their alt text")`.
- `it("should append a reference for each image not referenced")`.
- `it("should drop the factory's number from a stored image's name")`: `01-sketch.png` → `sketch.png`; `12-a-b.png` → `a-b.png`; `sketch.png`, `1-sketch.png` unchanged. (supports Copying)
- `it("should leave image references out of the text a task is named from")`: references and their blank lines removed, other text and non-dialog images (`![x](https://…)`) kept; only references → whole text.

`apps/desktop/src/dialogs/markdown-format.test.ts` (supports Writing markdown)
- `it("should wrap the selection in bold, italic or code markers")`.
- `it("should put the markers around the cursor if nothing is selected")`.
- `it("should make the selection's first line a heading")`.
- `it("should make each selected line a list item")`.
- `it("should fence a selection over several lines")`.
- `it("should make a link with url selected")`, `it("should make an empty link with the cursor in its text")`.

`apps/desktop/src/app/task-slugs.test.ts` (supports Taken names)
- `it("should read the taken name from an already-exists refusal")`: other codes and non-refusals → undefined.
- `it("should suffix a name")`: `add-due-dates`, 2 → `add-due-dates-2`.
- `it("should drop whole words to keep a suffixed name within 50 characters")`.

`apps/desktop/src/app/submit-shortcut.test.ts` (supports Keyboard)
- `it("should use Cmd on macOS and Ctrl elsewhere")`: label and matching for `MacIntel` vs `Linux x86_64`; plain Enter never matches.

### 4. End to end

- `e2e-tests/tests/attachments.spec.js` (changed): no Short name; "Add due dates to tasks" + "Add images" `screenshot.png` writes `![screenshot](screenshot.png)` into the description; after adding, the task is `add-due-dates-tasks` (no image words, real derivation) and its description references `01-screenshot.png`; rest of the flow unchanged.
- `e2e-tests/tests/refusals.spec.js` (changed step): adding "Add due dates" while `add-due-dates` exists closes the dialog and shows the new task, stored as `add-due-dates-2`.
- `e2e-tests/tests/archive.spec.js` (changed step): copy of `remote-sync` ("Sync todos with a remote server", named with `--slug`) and "Add to backlog" with no Short name → new task `sync-todos-remote-server` in Not started.
- `happy-path.spec.js`, `titles.spec.js` (changed): drop the Short name fill; use the slug the description derives.
