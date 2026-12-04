## Walking skeleton

- [ ] Create every type and signature of design.md's `## Types & Signatures` in the files it names, wired end to end, with trivial bodies and no new behaviour or tests: the `domain/attachment` aggregate (`MediaType`, `ImageBytes`/`MAX_IMAGE_BYTES`, `AttachmentName`, `Attachment`, declared in `domain/mod.rs`), `Task::ensure_attachable`, `TaskError::AttachmentNotFound` with code `attachment-not-found` (and in the error-codes test's list), `FactoryPaths::attachments_dir`, the `AttachmentRepository` port with `FileAttachmentRepository` (`infrastructure/repositories/mod.rs`), `TaskAttacher`/`TaskAttacherApi` and `AttachmentFinder`/`AttachmentFinderApi` (`domain/services/mod.rs`), `Services.attacher`/`attachment_finder` built in `Services::over`, `Command::Attach` (in `Command::task()`) dispatched under `on_task` to `commands::attach`, `Query::Attachment` answered by `queries::attachment`, `Reply::Attachment`/`AttachmentContent` in `views!`, `views/attachment_view.rs` (`AttachmentView`, `AttachmentContentView`, declared in `views/mod.rs`), `TaskView.attachments` (`None` in `From<Task>`), the two routes in `http/mod.rs` (upload route with `DefaultBodyLimit::max(MAX_IMAGE_BYTES)`) and their handlers in `http/tasks.rs`, `--image` on `add`/`answer`/`feedback` in `cli/mod.rs` passed through `main.rs`, `cli/image_file.rs` (`ImageFile`), the new `run` signatures of `add.rs`/`answer.rs`/`feedback.rs`, `HttpTransport::send_image` and its `Command::Attach` arm; on the desktop `Attachment`, `Task.attachments?`, `TaskDetail.attachments`, `Factory.attach`/`attachment` in `http-factory.ts` and `fake-factory.ts` (`fake-task.ts` `attach`, `images: {}` on created and seeded tasks), `app/images.ts`, `attachImages` and the optional `images` of `sendFeedback`/`sendAnswer` in `app/moves.ts`, `app/ImageDrop.tsx`, `task/TaskImages.tsx`, the `added` shape of `NewTaskDialog`, and the `URL.createObjectURL`/`revokeObjectURL` stubs in `test-setup.ts`. Add `attachments: None` (or `attachments: []` on a desktop `TaskDetail`) to every existing literal of `TaskView` and `TaskDetail` in tests and builders, and `images: vec![]` to existing callers of the CLI `run` functions. Done when `cargo build` passes and `scripts/run-tests.sh --rust --web-ui --web` pass unchanged.

## Behaviour

- [ ] `it_should_attach_an_image_to_a_task_in_the_backlog` (`crates/factory-core/src/api/tests.rs`): `Attach` stores the image as `attachments/01-screenshot.png`, answers its view with the absolute path, and leaves the task record unchanged.
- [ ] `it_should_parse_the_image_media_types` (`domain/attachment/media_type.rs`): the four `image/*` types parse to their variants and back with `as_str`.
- [ ] `it_should_accept_an_image_up_to_10_mib` (`domain/attachment/image_bytes.rs`): 1 byte and exactly 10 MiB are accepted.
- [ ] `it_should_number_the_name_given` (`domain/attachment/attachment_name.rs`): the number is written with at least two digits, the extension comes from the media type.
- [ ] `it_should_number_attachments_in_the_order_attached` (`api/tests.rs`): the next attachment takes the highest number plus one.
- [ ] `it_should_keep_only_safe_characters_of_the_name_given` (`attachment_name.rs`): folders and extension dropped, lowercased, runs of other characters as one `-`, trimmed, cut to 40.
- [ ] `it_should_name_an_image_without_a_usable_name_image` (`attachment_name.rs`): an empty stem becomes `image`.
- [ ] `it_should_read_a_stored_name` (`attachment_name.rs`): stored names parse with their number and media type; other file names are `None`.
- [ ] `it_should_attach_to_a_blocked_task_and_to_a_plan_waiting_for_review` (`api/tests.rs`): a blocked task and a task in ready-to-build accept images.
- [ ] `it_should_fail_to_attach_if_the_task_does_not_wait_on_a_human` (`api/tests.rs`): planning and closed tasks refuse with `illegal-move` "cannot attach images to a task in <phase>" and nothing is stored.
- [ ] `it_should_fail_to_attach_if_the_task_is_missing` (`api/tests.rs`): `not-found`.
- [ ] `it_should_fail_to_attach_if_it_is_not_an_image` (`api/tests.rs`): `application/pdf` is `invalid-input` and nothing is stored.
- [ ] `it_should_fail_to_parse_another_media_type` (`media_type.rs`): other types and `""` fail with "an image must be PNG, JPEG, GIF or WebP, not '<value>'".
- [ ] `it_should_list_the_attachments_in_the_task_status` (`api/tests.rs`): `Status` carries the attachments in order with absolute paths, `[]` without a folder; list views carry none.
- [ ] `it_should_read_an_attachment_by_its_name` (`api/tests.rs`): `Query::Attachment` answers the bytes and media type.
- [ ] `it_should_fail_to_read_an_attachment_the_task_does_not_list` (`api/tests.rs`): any other name, `../task.json` included, is `attachment-not-found`.
- [ ] `it_should_show_an_attachment_line_per_image_after_the_task_files` (`views/task_view.rs`): one `  attachment:   <path>` line per image after `task files:`.
- [ ] `it_should_attach_an_image_sent_as_its_bytes` (`crates/factory-server/src/http/tests.rs`): the upload route attaches the raw body with its `Content-Type` and `name`, answers the view and publishes `changed`.
- [ ] `it_should_attach_an_image_larger_than_a_json_body` (`http/tests.rs`): a 3 MiB image goes through.
- [ ] `it_should_fail_to_attach_a_body_over_10_mib` (`http/tests.rs`): 10 MiB + 1 byte is refused as a body too large and nothing is stored.
- [ ] `it_should_fail_to_attach_a_body_without_a_media_type` (`http/tests.rs`): no `Content-Type` is refused with the media type message.
- [ ] `it_should_serve_an_attachment_with_its_media_type` (`http/tests.rs`): the GET route answers the bytes with their `Content-Type`, and 404 `attachment-not-found` for an unknown name.
- [ ] `it_should_add_a_task_with_its_images` (`crates/factory-cli/src/cli/add.rs`): `--image` files are attached in order after the add, and the add's view is printed.
- [ ] `it_should_know_the_media_type_of_a_file_extension` (`media_type.rs`): known extensions in any case map to their type, others to `None`.
- [ ] `it_should_fail_to_add_if_an_image_is_not_png_jpeg_gif_or_webp` (`cli/add.rs`): an unknown extension is refused before the task is added.
- [ ] `it_should_fail_to_add_if_an_image_cannot_be_read` (`cli/add.rs`): an unreadable file is refused before the task is added.
- [ ] `it_should_answer_with_images` (`cli/answer.rs`): images are attached, then the task is answered.
- [ ] `it_should_send_feedback_with_images` (`cli/feedback.rs`): images are attached, then the plan is sent back.
- [ ] `it_should_fail_to_send_feedback_if_an_image_is_over_10_mib` (`cli/feedback.rs`): the size is refused before anything is sent and the task stays in ready-to-build.
- [ ] `it_should_fail_if_image_is_empty` (`image_bytes.rs`): "an image must not be empty".
- [ ] `it_should_fail_if_image_is_over_10_mib` (`image_bytes.rs`): "an image must be at most 10 MiB, not <n> bytes".
- [ ] `it_should_attach_an_image_through_a_server` (`cli/http_transport.rs`): `Attach` reaches the upload route as raw bytes and answers the view; `Attach` joins `commands_on` for the unusual-names test.
- [ ] `it("should add a task with the images picked")` (`apps/desktop/src/dialogs/NewTaskDialog.test.tsx`): picked images show as thumbnails and are attached in order after the add.
- [ ] `it("should accept PNG, JPEG, GIF and WebP images up to 10 MiB")` (`app/images.test.ts`): `imageProblem` is undefined for them.
- [ ] `it("should take an image pasted into the description")` (`NewTaskDialog.test.tsx`): a pasted image file becomes a thumbnail; the text is unchanged.
- [ ] `it("should take only the files of a paste or a drop")` (`app/images.test.ts`): `filesOf` keeps the file items only.
- [ ] `it("should take an image dropped on the description")` (`NewTaskDialog.test.tsx`)
- [ ] `it("should drop an image removed before adding")` (`NewTaskDialog.test.tsx`): "Remove <name>" keeps it from being attached.
- [ ] `it("should say why a file is not taken")` (`NewTaskDialog.test.tsx`): a PDF is refused with its message and not attached.
- [ ] `it("should refuse a file that is not one of those images")` (`app/images.test.ts`)
- [ ] `it("should refuse an image over 10 MiB")` (`app/images.test.ts`)
- [ ] `it("should keep the task added and not plan it if an image is refused")` (`NewTaskDialog.test.tsx`): the added state says "Not every image was attached." and planning is not started.
- [ ] `it("should send feedback with the images picked")` (`apps/desktop/src/task/TaskAside.test.tsx`): images attached first, then the feedback.
- [ ] `it("should answer a blocked task with the images picked")` (`TaskAside.test.tsx`)
- [ ] `it("should keep the comment and the images if an image is refused")` (`TaskAside.test.tsx`): nothing else sent, the form kept.
- [ ] `it("should show the task's images beside it")` (`TaskAside.test.tsx`): an "Images" list of "Open <name>" thumbnails, none for a task without images.
- [ ] `it("should open an image at full size")` (`TaskAside.test.tsx`): a dialog titled with the name shows the image.
- [ ] `it("should send answers with the images picked")` (`apps/desktop/src/task/QuestionsPanel.test.tsx`): images attached before the answers.
- [ ] `it("should attach an image as its bytes")` (`apps/desktop/src/api/http-factory.test.ts`): one POST to `…/attachments?name=` with the File as body and its content type.
- [ ] `it("should read an attachment as a blob")` (`http-factory.test.ts`)
- [ ] `it("should give a task detail the attachments of its status")` (`http-factory.test.ts`): `[]` when the status has none.

## Adapters

- [ ] `FileAttachmentRepository`: `it_should_list_attachments_by_their_number`: listed by number with their sizes; files that are no attachment name are ignored.
- [ ] `FileAttachmentRepository`: `it_should_list_no_attachments_without_a_folder`.
- [ ] `FileAttachmentRepository`: `it_should_read_back_what_it_inserted`: content equals the bytes inserted and no temporary file is left.

## End to end

- [ ] Make `e2e-tests/fakes/agent.mjs` add "## Images" with the name of each of `task.attachments` to the plan it writes, then add `e2e-tests/tests/attachments.spec.js` `images added with a task, an answer and feedback reach its agent and its page` as design.md's Test Plan group 4 says. Passes with `scripts/run-tests.sh --e2e`, as do the existing specs.

## Documentation

- [ ] Document images: the README's CLI table (`--image` on `add`, `answer`, `feedback`), `docs/server.md` (the two routes, the 10 MiB body limit on the upload), `docs/how-it-works.md` (`attachments/` in the task folder, when images can be attached, `attachments` in `factory status`), and in `skills/factory-plan`, `factory-build`, `factory-verify` and `factory-publish` `SKILL.md` a line next to `comment` in the input they read: "`attachments`, if any: images the human attached; open each `path` and look at it with the description".

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [ ] Manual (agent), CLI: with `FACTORY_HOME` in a temp dir and a temp git repository initialised for the factory, start `factory serve --listen 127.0.0.1:<free port>`; write a small PNG and a JPEG; run `factory add "Fix the overflowing list" --slug overflow --image <png> --image <jpeg>` and assert `factory status overflow` prints two `attachment:` lines after `task files:` and `factory status overflow --json` has `attachments` with `01-…png` and `02-…jpg` whose files equal the originals byte for byte; run `factory add "x" --image notes.txt` and assert `invalid-input` and that `factory list` shows no new task; `curl` `GET …/tasks/overflow/attachments/01-<name>.png` and assert `Content-Type: image/png` and the bytes; `curl` a 3 MiB PNG to `POST …/tasks/overflow/attachments?name=big.png` and assert 200, then a 10 MiB + 1 byte body and assert 400 "invalid body: … length limit exceeded".
- [ ] Manual (agent), board: with the same server, open its page in the Playwright browser; in New task, pick two images with "Add images", dispatch a paste carrying a PNG into the description, assert three thumbnails (screenshot), remove one, "Add to backlog"; open the task and assert the side's "Images" list shows the two attached images and "Open <name>" opens a dialog with the full image (screenshot); assert the network log shows one `POST …/attachments` per image after the add; then stop the server and delete the temp `FACTORY_HOME` and repository.
