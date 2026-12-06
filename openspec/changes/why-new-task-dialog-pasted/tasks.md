## Walking skeleton

- [ ] Create every type and signature of design.md's `## Types & Signatures` in the files it names, bodies returning trivial values: `Factory.attach` returns `Attachment` (HTTP factory parses the reply, fake returns the attachment it stored); `attachImages` returns `Attachment[]`; `addTask(project, description)` without the slug; `editDescription`; `task-slugs.ts`, `submit-shortcut.ts`, `edited-text.ts`, `markdown-format.ts`, `description-images.ts`; `ImageDrop` with `onAdd`/`onRemove`/`hint` (QuestionsPanel, ChecksPanel, TaskAside adapted with the same behaviour); `PlanMarkdown` with optional `images`; `MarkdownEditor` rendering the existing text box inside `ImageDrop`; `NewTaskDialog` using it and without the Short name field. Update existing tests and e2e specs that fill "Short name" only as far as needed to keep them passing (TaskAside copy test, NewTaskDialog short-name tests rewritten in their Behaviour tasks below). Done when `scripts/run-tests.sh --lint --web` passes.

## Behaviour

- [ ] Writing markdown: `should not ask for a short name`, `should bold the selected text`, `should preview the description as markdown with its images in place`, `should say there is nothing to preview if the description is blank`; with `markdown-format.test.ts`: `should wrap the selection in bold, italic or code markers`, `should put the markers around the cursor if nothing is selected`, `should make the selection's first line a heading`, `should make each selected line a list item`, `should fence a selection over several lines`, `should make a link with url selected`, `should make an empty link with the cursor in its text`.
- [ ] Images inline: `should write a pasted image into the description at the cursor`, `should give a second image of the same name a name of its own`, `should write a dropped image into the description`, `should write an image picked with Add images at the end if the description was never focused`, `should take an image and its reference out when removed`, `should not show or attach an image whose reference was deleted`, `should say why a file is not taken`; with `description-images.test.ts`: `should name an image file-safe by its media type`, `should number a name already taken`, `should insert references on lines of their own at the cursor`, `should list referenced images once in order of first reference`, `should remove every reference to an image and the lines left blank`.
- [ ] Adding with images: `should add a task to the backlog`, `should add a task and start planning it`, `should attach images in the order the description references them and point the description at them`, `should keep the task added and not plan it if an image is refused`, `should keep the task added and not plan it if its description cannot be edited`, `should keep the dialog busy while the task is added`; with `description-images.test.ts`: `should point references at stored names and keep their alt text`.
- [ ] Taken names: `should add the task under the next free name if its name is taken`, `should add the task under the next name still free`, `should fail to add if the factory refuses it for another reason, in its words`; with `task-slugs.test.ts`: `should read the taken name from an already-exists refusal`, `should suffix a name`, `should drop whole words to keep a suffixed name within 50 characters`.
- [ ] Keyboard: `should add and start planning on Ctrl+Enter`, `should not add on Ctrl+Enter if the description is blank`, `should start planning the task added, not add it again, on Ctrl+Enter`; with `submit-shortcut.test.ts`: `should use Cmd on macOS and Ctrl elsewhere`.
- [ ] Copying a cancelled task (`TaskAside.test.tsx`): `should copy a cancelled task into a new task with its images`, `should copy a cancelled task without appending references it already has`, `should copy a cancelled task without the images it cannot read`; with `description-images.test.ts`: `should append a reference for each image not referenced`.

## Adapters

- [ ] HTTP factory (`http-factory.test.ts`): `should attach an image and answer what the factory stored`.

## End to end

- [ ] `attachments.spec.js`: no Short name; the picked image is referenced in the description and the stored description references `01-screenshot.png`.
- [ ] `refusals.spec.js`: adding "Add due dates" while `add-due-dates` exists adds `add-due-dates-2`, replacing the taken-short-name step.
- [ ] `archive.spec.js`: copy and add with no Short name, added under the next free name.
- [ ] `happy-path.spec.js`: drop the Short name fill and use the derived slug.
- [ ] `titles.spec.js`: drop the Short name fill and use the derived slug.

## Verification

- [ ] Run `scripts/run-tests.sh --rust --web-ui --web --e2e` and `scripts/run-tests.sh --lint`, and `cargo build`; all pass.
- [ ] Manual (agent), writing and preview: start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temporary directory and an initialised project; in the Playwright MCP browser open "New task", type a `## Why` description, use each toolbar button, paste a PNG through a synthetic `ClipboardEvent` with a `DataTransfer` file at the cursor; assert the text box value, the strip, then click "Preview" and take a screenshot showing the heading and the image in place.
- [ ] Manual (agent), adding: in the same server, add the task with two images referenced in reverse order of picking with Ctrl+Enter; assert with `factory status <slug> --json` the attachments `01-…`, `02-…` in text order, the description pointing at them, and the phase `planning`; add a second task with the same description and assert it is stored as `<slug>-2`. Stop the server and delete the temporary `FACTORY_HOME`.
