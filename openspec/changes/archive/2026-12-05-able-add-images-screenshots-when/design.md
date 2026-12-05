## Review

- Decided (Q1): images can be attached from the board's New task dialog (paste, drop, pick) and with `factory add --image <path>` (repeatable).
- Decided (Q2): also with the answer to a blocked task and with plan feedback, on the board and with `--image` on `factory answer` and `factory feedback`; so an image can be attached whenever the task waits on a human (backlog, ready-to-build, blocked), never while an agent works.
- One upload route per image with the raw bytes as body (`POST …/attachments?name=`, 10 MiB limit on that route only), not base64 in JSON bodies (2 MiB cap for every route, a new crate) nor multipart (axum feature, CLI multipart). Cost: add and uploads are separate calls, so a refused image leaves the task added without it; the CLI checks every image before sending anything to make that rare.
- A new `Attach` command (under the task's lock, so numbering never races) and `Attachment` query, not a side channel to the files: events, locks and both transports work as for every verb.
- Agents get images through `factory status`: `attachments` with absolute paths (status only, like `task_dir`); the skills tell them to look. The title agent ignores images.
- New types: `MediaType`, `ImageBytes`, `AttachmentName`, `Attachment`, port `AttachmentRepository` + `FileAttachmentRepository`, `TaskAttacher`/`TaskAttacherApi`, `AttachmentFinder`/`AttachmentFinderApi`, `AttachmentView`, `AttachmentContentView`, `Command::Attach`, `Query::Attachment`, `TaskError::AttachmentNotFound` (code `attachment-not-found`), CLI `ImageFile`; desktop `Attachment`, `ImageDrop`, `TaskImages`, `app/images.ts`. Changed: `Task` (`ensure_attachable`), `TaskView.attachments`, `Services`, `Reply`, `FactoryPaths`, desktop `Factory`/`TaskDetail`.
- Stored files: new `tasks/<slug>/attachments/<NN>-<stem>.<ext>`; a task folder without it reads as no attachments; `task.json` unchanged. HTTP: two new routes; CLI: `--image` on three verbs, `attachment:` lines in the task text.
- Out of scope: deleting or replacing an attachment; images on findings decisions; images in the pull request; a per-task count limit.
- Assumptions: PNG, JPEG, GIF, WebP only, 10 MiB each, type from the `Content-Type` (board) or file extension (CLI), bytes not sniffed; the board checks type and size before sending with the same rules; on the board an image refused after the add leaves the dialog in its added state.
- Risks: clipboard paste and OS drag-and-drop in the Tauri webview are only checked by hand; a big image is held in memory once per upload.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Types of task attachments (green = new, yellow = changed)
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  class Command:::changed
  class Query:::changed
  class TaskAttacher:::new
  class AttachmentFinder:::new
  class AttachmentRepository:::new
  class FileAttachmentRepository:::new
  class Attachment:::new
  class AttachmentName:::new
  class MediaType:::new
  class ImageBytes:::new
  class Task:::changed
  class TaskView:::changed
  class AttachmentView:::new
  class TaskRepository
  Command --> TaskAttacher : Attach
  Query --> AttachmentFinder : Attachment, Status
  TaskAttacher --> TaskRepository : find
  TaskAttacher --> Task : ensure_attachable
  TaskAttacher --> AttachmentRepository : list, insert
  AttachmentFinder --> AttachmentRepository : list, content
  AttachmentRepository <|.. FileAttachmentRepository
  Attachment --> AttachmentName
  AttachmentName --> MediaType
  TaskView --> AttachmentView : attachments
```

```mermaid
---
title: factory add --image bug.png, through the server
---
sequenceDiagram
  box rgb(212,245,212) New
    participant Image as ImageFile
    participant Attacher as TaskAttacher
    participant Files as FileAttachmentRepository
  end
  box rgb(255,241,194) Changed
    participant Add as cli add
    participant Http as HttpTransport
    participant Route as POST …/attachments
    participant Api as Api (commands)
  end
  box Unchanged
    participant Tasks as TaskRepository
  end
  Add->>Image: read_all([bug.png])
  alt unreadable, not an image, over 10 MiB
    Image-->>Add: CliError invalid-input (nothing sent)
  end
  Add->>Http: execute(Add{description, slug})
  Http-->>Add: TaskView
  Add->>Image: attach_all(client, slug, images)
  Image->>Http: execute(Attach{task, name, media_type, content})
  Http->>Route: bytes, Content-Type, ?name=bug.png
  Route->>Api: Factory::execute(Attach)
  Api->>Attacher: attach(slug, "bug.png", Png, bytes) under lock
  Attacher->>Tasks: find(slug)
  alt task not waiting on a human
    Attacher-->>Api: IllegalMove (illegal-move)
  end
  Attacher->>Files: list(slug)
  Attacher->>Files: insert(slug, 01-bug.png, bytes)
  Api-->>Route: AttachmentView
  Route-->>Http: 200 {name, media_type, bytes, path}
```

```mermaid
---
title: Board, Add and start planning with images
---
sequenceDiagram
  box rgb(212,245,212) New
    participant Drop as ImageDrop
  end
  box rgb(255,241,194) Changed
    participant Dialog as NewTaskDialog
    participant Moves as moves
    participant Port as http-factory
  end
  Drop-->>Dialog: onChange([bug.png])
  Dialog->>Moves: addTask(project, description, slug)
  Moves->>Port: add → Task
  Dialog->>Moves: attachImages(project, slug, [bug.png])
  Moves->>Port: attach(project, slug, bug.png)
  alt refused
    Port-->>Dialog: Refusal → added state "Not every image was attached."
  end
  Dialog->>Moves: startPlanning(project, slug)
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/attachment/mod.rs
pub mod attachment;
pub mod attachment_name;
pub mod image_bytes;
pub mod media_type;
// crates/factory-core/src/domain/mod.rs: `pub mod attachment;`
```

```rust
// crates/factory-core/src/domain/attachment/media_type.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaType {
    Png,
    Jpeg,
    Gif,
    Webp,
}

impl MediaType {
    /// `image/png`, `image/jpeg`, `image/gif` or `image/webp`; fails with
    /// "an image must be PNG, JPEG, GIF or WebP, not '<value>'".
    pub fn parse(value: &str) -> Result<Self, ValidationError>;
    /// `png`, `jpg`, `jpeg`, `gif`, `webp`, any case; `None` for any other.
    pub fn from_extension(extension: &str) -> Option<Self>;
    /// `image/png`, …
    pub fn as_str(self) -> &'static str;
    /// `png`, `jpg`, `gif`, `webp`.
    pub fn extension(self) -> &'static str;
}

impl fmt::Display for MediaType;
```

```rust
// crates/factory-core/src/domain/attachment/image_bytes.rs
/// 10 MiB.
pub const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageBytes(Vec<u8>);

impl ImageBytes {
    /// Fails with "an image must not be empty", or "an image must be at
    /// most 10 MiB, not <n> bytes".
    pub fn new(bytes: Vec<u8>) -> Result<Self, ValidationError>;
    pub fn as_slice(&self) -> &[u8];
    pub fn size(&self) -> u64;
}
```

```rust
// crates/factory-core/src/domain/attachment/attachment_name.rs
const FALLBACK_STEM: &str = "image";
const MAX_STEM_CHARS: usize = 40;

/// `<NN>-<stem>.<ext>`: ordered by its number.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct AttachmentName {
    number: u32,
    file_name: String,
}

impl AttachmentName {
    /// From the name a human gave the image: its file name without folders
    /// and extension, lowercased, runs of other than `a-z0-9` as one `-`,
    /// `-` trimmed, cut to 40 chars, `image` if empty; number at least two
    /// digits; extension from the media type.
    pub fn numbered(number: u32, given: &str, media_type: MediaType) -> Self;
    /// A stored file's name, when it is one (`<digits>-<rest>.<known ext>`);
    /// `None` for any other file.
    pub fn parse(stored: &str) -> Option<Self>;
    pub fn number(&self) -> u32;
    pub fn media_type(&self) -> MediaType;
    pub fn as_str(&self) -> &str;
}

impl fmt::Display for AttachmentName;
```

```rust
// crates/factory-core/src/domain/attachment/attachment.rs
/// An image a human attached to a task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    pub name: AttachmentName,
    pub bytes: u64,
}

impl Attachment {
    pub fn media_type(&self) -> MediaType;
}
```

```rust
// crates/factory-core/src/domain/task/task.rs
impl Task {
    /// Ok while the task waits on a human; else `IllegalMove { action:
    /// "attach images to", phase }`.
    pub fn ensure_attachable(&self) -> Result<(), TaskError>;
}
```

```rust
// crates/factory-core/src/domain/task/errors.rs
pub enum TaskError {
    // … existing variants
    /// code `attachment-not-found`
    #[error("attachment '{name}' not found for task '{slug}'")]
    AttachmentNotFound { slug: TaskSlug, name: String },
}
```

```rust
// crates/factory-core/src/infrastructure/shared/factory_paths.rs
impl FactoryPaths {
    /// The images attached to the task, next to its record.
    pub fn attachments_dir(&self, slug: &TaskSlug) -> PathBuf;
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/file_attachment_repository.rs
pub trait AttachmentRepository: Send + Sync {
    /// The task's attachments by number; none without an attachments
    /// folder. Files that are no attachment name are ignored.
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<Attachment>>;
    /// Writes the image whole: a temporary file, then a rename.
    fn insert(&self, slug: &TaskSlug, attachment: &Attachment, content: &ImageBytes)
        -> anyhow::Result<()>;
    fn content(&self, slug: &TaskSlug, name: &AttachmentName) -> anyhow::Result<Vec<u8>>;
}

/// Keeps a task's images in `tasks/<slug>/attachments/`.
pub struct FileAttachmentRepository {
    paths: FactoryPaths,
}

impl FileAttachmentRepository {
    pub fn new(paths: FactoryPaths) -> Self;
}

impl AttachmentRepository for FileAttachmentRepository;
```

```rust
// crates/factory-core/src/domain/services/task_attacher.rs
pub struct TaskAttacher {
    tasks: Arc<dyn TaskRepository>,
    attachments: Arc<dyn AttachmentRepository>,
}

impl TaskAttacher {
    pub fn new(tasks: Arc<dyn TaskRepository>, attachments: Arc<dyn AttachmentRepository>) -> Self;
}

pub trait TaskAttacherApi: Send + Sync {
    /// Attaches the image under the next number, if the task waits on a
    /// human. The caller holds the task's lock.
    fn attach(
        &self,
        slug: &TaskSlug,
        given_name: &str,
        media_type: MediaType,
        content: ImageBytes,
    ) -> Result<Attachment, TaskError>;
}

impl TaskAttacher {
    /// Highest number among the task's attachments, plus one.
    fn next_name(&self, slug: &TaskSlug, given_name: &str, media_type: MediaType)
        -> Result<AttachmentName, TaskError>;
}
```

```rust
// crates/factory-core/src/domain/services/attachment_finder.rs
pub struct AttachmentFinder {
    tasks: Arc<dyn TaskRepository>,
    attachments: Arc<dyn AttachmentRepository>,
}

impl AttachmentFinder {
    pub fn new(tasks: Arc<dyn TaskRepository>, attachments: Arc<dyn AttachmentRepository>) -> Self;
}

pub trait AttachmentFinderApi: Send + Sync {
    /// Fails with `NotFound` if the task does not exist.
    fn list(&self, slug: &TaskSlug) -> Result<Vec<Attachment>, TaskError>;
    /// An attachment the task lists, with its bytes; `AttachmentNotFound`
    /// for any other name.
    fn read(&self, slug: &TaskSlug, name: &str) -> Result<(Attachment, Vec<u8>), TaskError>;
}
```

```rust
// crates/factory-core/src/wiring.rs
pub struct Services {
    // … existing fields
    pub attacher: TaskAttacher,
    pub attachment_finder: AttachmentFinder,
}
// Services::over: attachments = Arc::new(FileAttachmentRepository::new(paths.clone()))
```

```rust
// crates/factory-core/src/api/command.rs
pub enum Command {
    // … existing variants
    /// Attach an image to a task: the name it was given, its media type
    /// as typed, its bytes.
    Attach { task: String, name: String, media_type: String, content: Vec<u8> },
}
// Command::task(): Self::Attach { task, .. } => Some(task)

// crates/factory-core/src/api/query.rs
pub enum Query {
    // … existing variants
    /// One image of a task, by its attachment name.
    Attachment { task: String, name: String },
}
```

```rust
// crates/factory-core/src/api/commands.rs
// execute: Command::Attach { .. } => on_task(services, task, |slug| attach(services, slug, name, media_type, content))
fn attach(
    services: &Services,
    slug: &TaskSlug,
    name: String,
    media_type: String,
    content: Vec<u8>,
) -> Result<AttachmentView, ApiError>;

// crates/factory-core/src/api/queries.rs
// answer: Query::Attachment { task, name } => Ok(attachment(services, task, name)?.into())
fn attachment(services: &Services, task: String, name: String) -> Result<AttachmentContentView, ApiError>;
/// As before, plus `attachments: Some(<the task's, in order>)`.
fn status(services: &Services, task: String) -> Result<TaskView, ApiError>;
```

```rust
// crates/factory-core/src/api/reply.rs
pub enum Reply {
    // … existing variants
    Attachment(AttachmentView),
    AttachmentContent(AttachmentContentView),
}
// views!(…, Attachment(AttachmentView), AttachmentContent(AttachmentContentView))
```

```rust
// crates/factory-core/src/views/attachment_view.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentView {
    pub name: String,
    pub media_type: String,
    pub bytes: u64,
    /// Absolute, on the factory's machine.
    pub path: String,
}

impl AttachmentView {
    /// `path` is `dir` joined with the name.
    pub fn new(attachment: Attachment, dir: &Path) -> Self;
}

/// "attached <name>: <path>"
impl fmt::Display for AttachmentView;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AttachmentContentView {
    pub name: String,
    pub media_type: String,
    #[serde(skip)]
    pub content: Vec<u8>,
}

/// "<name> (<media type>, <n> bytes)"
impl fmt::Display for AttachmentContentView;
```

```rust
// crates/factory-core/src/views/task_view.rs
pub struct TaskView {
    // … existing fields
    /// The task's images, in the order attached. Only `factory status`
    /// fills it in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentView>>,
}
// From<Task>: attachments: None
// Display: after `task files:`, one "  attachment:   <path>" per attachment
```

```rust
// crates/factory-server/src/http/mod.rs
// .route(&format!("{task}/attachments"),
//        post(tasks::attach).layer(DefaultBodyLimit::max(MAX_IMAGE_BYTES)))
// .route(&format!("{task}/attachments/{{name}}"), get(tasks::attachment))

// crates/factory-server/src/http/tasks.rs
/// `POST …/attachments?name=`: the body is the image, `Content-Type` its
/// media type; no name is `image`.
pub async fn attach(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
    headers: HeaderMap,
    RawBody(body): RawBody,
) -> Answer;

/// `GET …/attachments/{name}`: the image's bytes, with its media type.
pub async fn attachment(
    State(factory): State<Factory>,
    Segments((project, task, name)): Segments<(String, String, String)>,
    Params(query): Params<RequestQuery>,
) -> Result<([(HeaderName, String); 1], Vec<u8>), HttpError>;
```

```rust
// crates/factory-cli/src/cli/mod.rs
Add { description: String, #[arg(long)] slug: Option<String>,
      /// An image for the agents (PNG, JPEG, GIF, WebP). Repeat it.
      #[arg(long = "image", value_name = "PATH")] images: Vec<PathBuf> },
Feedback { task: String, text: String, #[arg(long = "image", value_name = "PATH")] images: Vec<PathBuf> },
Answer { task: String, answers: Vec<String>, #[arg(long = "image", value_name = "PATH")] images: Vec<PathBuf> },

// crates/factory-cli/src/cli/image_file.rs
/// An image read from disk and checked, ready to attach.
pub struct ImageFile {
    name: String,
    media_type: MediaType,
    content: ImageBytes,
}

impl ImageFile {
    /// Reads and checks every image, before anything is sent: an unknown
    /// extension is "'<path>' is not a PNG, JPEG, GIF or WebP image", an
    /// unreadable file "could not read the image '<path>': <error>", both
    /// `invalid-input`; a size refused by `ImageBytes`.
    pub fn read_all(paths: &[PathBuf]) -> Result<Vec<ImageFile>, CliError>;
    /// Attaches each, in order, stopping at the first refusal.
    pub fn attach_all(client: &Client, task: &str, images: Vec<ImageFile>) -> Result<(), CliError>;
}

// crates/factory-cli/src/cli/add.rs
pub fn run(client: &Client, description: String, slug: Option<String>, images: Vec<PathBuf>)
    -> Result<TaskView, CliError>;
// crates/factory-cli/src/cli/answer.rs
pub fn run(client: &Client, task: String, said: Vec<String>, images: Vec<PathBuf>)
    -> Result<TaskView, CliError>;
// crates/factory-cli/src/cli/feedback.rs
pub fn run(client: &Client, task: String, text: String, images: Vec<PathBuf>)
    -> Result<TaskView, CliError>;

// crates/factory-cli/src/cli/http_transport.rs
// execute: Command::Attach { .. } => self.send_image(on(&task, "/attachments").query("name", &name), &media_type, &content)
impl HttpTransport {
    /// Sends the bytes with their `Content-Type`; the answer is an `AttachmentView`.
    fn send_image(&self, request: ureq::Request, media_type: &str, content: &[u8])
        -> Result<Reply, CliError>;
}
```

```ts
// apps/desktop/src/api/factory.ts
/** An image a human attached to a task. */
export interface Attachment {
  name: string;
  media_type: string;
  bytes: number;
  path: string;
}
// Task: attachments?: Attachment[]  (only the task's status carries it)
// TaskDetail: attachments: Attachment[]
// Factory:
//   attach(project: string, slug: string, image: File): Promise<void>;
//   /** The bytes of one of the task's images. */
//   attachment(project: string, slug: string, name: string): Promise<Blob>;

// apps/desktop/src/api/http-factory.ts
// attach: POST ofTask(project, slug, "/attachments") + query name=image.name,
//         body the File, content-type image.type
// attachment: GET ofTask(project, slug, `/attachments/${name}`) → response.blob()
// task(): attachments: task.attachments ?? []

// apps/desktop/src/api/fake-task.ts
/** Refused unless the task waits on a human; numbered as the factory does. */
export function attach(fake: FakeTask, image: File): FakeTask;
// FakeTask gains `images: Record<string, Blob>` (by attachment name); createTask/seeded give none.

// apps/desktop/src/api/fake-factory.ts
// attach: answerLater("attach", () => change(project, slug, (task) => fakeTask.attach(task, image)))
// attachment: answerLater("attachment", () => <the Blob, or Refusal "attachment '<name>' not found for task '<slug>'">)

// apps/desktop/src/app/images.ts
export const IMAGE_TYPES = ["image/png", "image/jpeg", "image/gif", "image/webp"] as const;
export const MAX_IMAGE_BYTES = 10 * 1024 * 1024;
/** Why a file cannot be attached, or undefined when it can. */
export function imageProblem(file: File): string | undefined;
/** The files a paste or a drop carries; other items are left out. */
export function filesOf(transfer: DataTransfer | null): File[];

// apps/desktop/src/app/moves.ts
export function attachImages(project: string, slug: string, images: File[]): Promise<void>;
export function sendFeedback(project: string, slug: string, text: string, images: File[] = []): Promise<void>;
export function sendAnswer(project: string, slug: string, answer: Answer, images: File[] = []): Promise<void>;

// apps/desktop/src/app/ImageDrop.tsx
/** Wraps a text box: takes pasted and dropped images, and "Add images";
 * shows them with "Remove <name>", and says why a file is refused. */
export function ImageDrop(props: {
  images: File[];
  onChange(images: File[]): void;
  disabled?: boolean;
  children: ReactNode;
}): JSX.Element;

// apps/desktop/src/task/TaskImages.tsx
/** The task's images beside it; each opens at full size in a dialog. */
export function TaskImages(props: { slug: string; attachments: Attachment[] }): JSX.Element | null;

// apps/desktop/src/dialogs/NewTaskDialog.tsx
// added: { task: Task; missed: "planning" | "images" } | null

// apps/desktop/src/test-setup.ts
// URL.createObjectURL / URL.revokeObjectURL stubbed
```

```js
// e2e-tests/fakes/agent.mjs
// The plan it writes gains "## Images" listing the `name` of each of
// `task.attachments` when there are any.
```

## Call Stack

CLI add with images:

1. `main` → `add::run(client, description, slug, images)` → `ImageFile::read_all(&images)?` (per path: `MediaType::from_extension`, `fs::read`, `ImageBytes::new`).
2. `client.execute::<TaskView>(Command::Add { description, slug })`.
3. `ImageFile::attach_all(client, &view.slug, files)` → per image `client.execute::<AttachmentView>(Command::Attach { task, name, media_type, content })`; returns the add's view.

`answer::run` / `feedback::run`: `read_all` → `attach_all(client, &task, files)` → `client.execute(Command::Answer { … } | Command::Feedback { … })`.

Attach, on the server:

1. `HttpTransport::execute(Attach)` → `send_image(POST …/attachments?name=<name>, media_type, content)`.
2. `http::tasks::attach` → `selector`, `task_named`, `Content-Type` from `headers` (`""` when absent), `query.name` or `"image"` → `Factory::execute(project, Command::Attach { task, name, media_type, content: body.to_vec() })` → publishes `changed`.
3. `commands::execute` → `on_task(services, task, |slug| attach(services, slug, name, media_type, content))` (task lock held).
4. `attach` → `MediaType::parse(&media_type)?` → `ImageBytes::new(content)?` → `services.attacher.attach(slug, &name, media_type, content)?` → `AttachmentView::new(attachment, &services.paths.attachments_dir(slug))`.
5. `TaskAttacher::attach` → `tasks.find(slug)` (`NotFound`) → `task.ensure_attachable()?` → `next_name` (`attachments.list(slug)`, max number + 1, `AttachmentName::numbered`) → `attachments.insert(slug, &attachment, &content)` → `Attachment`.

Status: `queries::status` → as before → `services.attachment_finder.list(&slug)?` → `attachments: Some(views)` with `AttachmentView::new(_, &paths.attachments_dir(&slug))`.

Read an image:

1. `http::tasks::attachment` → `factory.query(project, Query::Attachment { task, name })` → `AttachmentContentView` (`try_into`) → `([(CONTENT_TYPE, media_type)], content)`.
2. `queries::attachment` → `TaskSlug::new(task)?` → `attachment_finder.read(&slug, &name)` → `tasks.find` (`NotFound`) → `attachments.list` → the one whose `as_str() == name` or `AttachmentNotFound` → `attachments.content(slug, &attachment.name)`.

Board:

- `NewTaskDialog.add(start)` → `addTask` → `attachImages(project, task.slug, images)` (each `factory.attach`; on refusal `setAdded({ task, missed: "images" })` and rethrow) → if `start`, `startPlanning` (refusal → `missed: "planning"`).
- `Verdict` → `sendFeedback(project, slug, text, images)` → `attachImages` then `factory.feedback`. `Comment` and `QuestionsPanel` → `sendAnswer(project, slug, answer, images)` → `attachImages` then `factory.answer`.
- `TaskAside` → `<TaskImages slug attachments={detail.attachments}>` → per attachment `factory.attachment(project, slug, name)` → `URL.createObjectURL(blob)` (revoked on unmount) → button "Open <name>" → `Dialog` titled `<name>` with the full image.
- `ImageDrop`: `onPaste`/`onDrop` on its wrapper → `filesOf(event.clipboardData | event.dataTransfer)` → files with an `imageProblem` are refused with the problem shown, the rest appended through `onChange`; a paste with no files is left to the text box.

## Test Plan

1. Through the entry point
   - `crates/factory-core/src/api/tests.rs`
     - `it_should_attach_an_image_to_a_task_in_the_backlog`: `Attach { name: "screenshot.png", media_type: "image/png", content }` answers `AttachmentView { name: "01-screenshot.png", media_type: "image/png", bytes, path: <attachments dir>/01-screenshot.png }`; the repository lists that attachment and its content equals the bytes; the task record equals the seeded one.
     - `it_should_number_attachments_in_the_order_attached`: with `01-screenshot.png` seeded, attaching `My Mockup (v2).JPEG` as `image/jpeg` answers `02-my-mockup-v2.jpg`.
     - `it_should_attach_to_a_blocked_task_and_to_a_plan_waiting_for_review`: a task blocked in building and one in ready-to-build both get `01-…`.
     - `it_should_fail_to_attach_if_the_task_does_not_wait_on_a_human`: planning (not blocked) and closed → `illegal-move` "cannot attach images to a task in planning" / "… in closed"; nothing listed.
     - `it_should_fail_to_attach_if_the_task_is_missing`: `not-found`.
     - `it_should_fail_to_attach_if_it_is_not_an_image`: `application/pdf` → `invalid-input` "an image must be PNG, JPEG, GIF or WebP, not 'application/pdf'"; nothing listed.
     - `it_should_list_the_attachments_in_the_task_status`: `Status` of a task with two attachments has `attachments: Some([01…, 02…])` with absolute paths; a task without the folder has `Some([])`; `List` views have `None`.
     - `it_should_read_an_attachment_by_its_name`: `Query::Attachment` answers `AttachmentContentView { name, media_type: "image/png", content }`.
     - `it_should_fail_to_read_an_attachment_the_task_does_not_list`: `../task.json` and `09-nothing.png` → `attachment-not-found` "attachment '../task.json' not found for task 'add-due-dates'".
   - `crates/factory-core/src/views/task_view.rs`
     - `it_should_show_an_attachment_line_per_image_after_the_task_files`: `  attachment:   <path>` lines after `task files:`, none when the list is empty or `None`.
   - `crates/factory-server/src/http/tests.rs`
     - `it_should_attach_an_image_sent_as_its_bytes`: `POST …/tasks/add-due-dates/attachments?name=screenshot.png` with `Content-Type: image/png` answers 200 with the attachment view, the file holds the bytes, and a `changed` event for the task follows.
     - `it_should_attach_an_image_larger_than_a_json_body`: a 3 MiB PNG body is attached.
     - `it_should_fail_to_attach_a_body_over_10_mib`: 10 MiB + 1 byte → 400 "invalid body: Failed to buffer the request body: length limit exceeded"; nothing stored.
     - `it_should_fail_to_attach_a_body_without_a_media_type`: no `Content-Type` → 400 "an image must be PNG, JPEG, GIF or WebP, not ''".
     - `it_should_serve_an_attachment_with_its_media_type`: `GET …/attachments/01-screenshot.png` → 200, the bytes, `Content-Type: image/png`; `GET …/attachments/09-nothing.png` → 404 `attachment-not-found`.
   - `crates/factory-cli/src/cli/add.rs`
     - `it_should_add_a_task_with_its_images`: `bug.png` and `mockup.JPG` in a temp dir → the task is added, its attachments are `01-bug.png` and `02-mockup.jpg` with the files' bytes, and the reply is the add's task view.
     - `it_should_fail_to_add_if_an_image_is_not_png_jpeg_gif_or_webp`: `notes.txt` → `invalid-input` "'<path>' is not a PNG, JPEG, GIF or WebP image"; no task.
     - `it_should_fail_to_add_if_an_image_cannot_be_read`: a missing path → `invalid-input` starting "could not read the image '<path>': "; no task.
   - `crates/factory-cli/src/cli/answer.rs`
     - `it_should_answer_with_images`: a task blocked on Q1, `Q1=b --image bug.png` → `01-bug.png` attached and the task resumed as by `Q1=b` alone.
   - `crates/factory-cli/src/cli/feedback.rs`
     - `it_should_send_feedback_with_images`: on ready-to-build, the image is attached and the task is back in planning.
     - `it_should_fail_to_send_feedback_if_an_image_is_over_10_mib`: a 10 MiB + 1 byte file → `invalid-input` "an image must be at most 10 MiB, not 10485761 bytes"; the task stays in ready-to-build with no attachment.
   - `crates/factory-cli/src/cli/http_transport.rs`
     - `it_should_attach_an_image_through_a_server`: `Attach` over HTTP answers the `AttachmentView` with the served factory's path and stores the bytes there; `Attach` is also added to `commands_on`, so the unusual-names test covers it.
   - `apps/desktop/src/dialogs/NewTaskDialog.test.tsx`
     - `it("should add a task with the images picked")`: upload `bug.png` and `mockup.jpg` with "Add images", both thumbnails shown, "Add to backlog" → the fake task has attachments `01-bug.png`, `02-mockup.jpg`, the dialog closes.
     - `it("should take an image pasted into the description")`: a paste carrying a PNG file adds its thumbnail and leaves the description as typed.
     - `it("should take an image dropped on the description")`
     - `it("should drop an image removed before adding")`: "Remove bug.png" → only `mockup.jpg` is attached.
     - `it("should say why a file is not taken")`: `notes.pdf` → "notes.pdf is not a PNG, JPEG, GIF or WebP image", no thumbnail, nothing attached.
     - `it("should keep the task added and not plan it if an image is refused")`: `refuse("attach", …)` with "Add and start planning" → alert with the refusal, "Added to the backlog as archive-old. Not every image was attached.", the task stays in the backlog.
   - `apps/desktop/src/task/TaskAside.test.tsx`
     - `it("should send feedback with the images picked")`: the image attached, then the task back in planning, notice "Feedback sent. The task is back in Planning.".
     - `it("should answer a blocked task with the images picked")`
     - `it("should keep the comment and the images if an image is refused")`: refusal shown, the task still blocked, comment and thumbnail still there.
     - `it("should show the task's images beside it")`: a seeded task with two attachments shows "Open 01-bug.png" and "Open 02-mockup.jpg" with images; a task with none shows no "Images" list.
     - `it("should open an image at full size")`: dialog titled "01-bug.png" with the image.
   - `apps/desktop/src/task/QuestionsPanel.test.tsx`
     - `it("should send answers with the images picked")`: images attached before the answers; notice "Answers sent. An agent resumed planning.".
   - `apps/desktop/src/api/http-factory.test.ts`
     - `it("should attach an image as its bytes")`: one `POST <address>/api/v1/projects/todo-cli/tasks/add-due-dates/attachments?name=bug.png` with `content-type: image/png` and the File as body.
     - `it("should read an attachment as a blob")`: `GET …/attachments/01-bug.png` → the Blob answered.
     - `it("should give a task detail the attachments of its status")`: `attachments` from the status, `[]` when absent.
2. Real adapters
   - `FileAttachmentRepository` (`crates/factory-core/src/infrastructure/repositories/file_attachment_repository.rs`)
     - `it_should_list_attachments_by_their_number`: `10-c.png`, `02-b.gif`, `01-a.webp` inserted → listed 01, 02, 10 with their sizes; `notes.txt` and `x.png` in the folder are ignored.
     - `it_should_list_no_attachments_without_a_folder`
     - `it_should_read_back_what_it_inserted`: `content` equals the inserted bytes and no temporary file is left.
3. Below the entry point
   - `crates/factory-core/src/domain/attachment/media_type.rs`
     - `it_should_parse_the_image_media_types`
     - `it_should_fail_to_parse_another_media_type`: `application/pdf`, `image/bmp`, `""` → the message.
     - `it_should_know_the_media_type_of_a_file_extension`: `PNG`, `jpg`, `jpeg`, `gif`, `webp` → some; `txt`, `""` → none.
   - `crates/factory-core/src/domain/attachment/image_bytes.rs`
     - `it_should_accept_an_image_up_to_10_mib`: 1 byte and exactly 10 MiB.
     - `it_should_fail_if_image_is_empty`
     - `it_should_fail_if_image_is_over_10_mib`
   - `crates/factory-core/src/domain/attachment/attachment_name.rs`
     - `it_should_number_the_name_given`: `(1, "screenshot.png", Png)` → `01-screenshot.png`; `(12, …)` → `12-…`; `(100, …)` → `100-…`.
     - `it_should_keep_only_safe_characters_of_the_name_given`: `"/tmp/My Mockup (v2).JPEG"` → `my-mockup-v2.jpg`; a 60-character stem is cut to 40.
     - `it_should_name_an_image_without_a_usable_name_image`: `""`, `".png"`, `"???.gif"` → stem `image`.
     - `it_should_read_a_stored_name`: `"02-my-mockup-v2.jpg"` → number 2, `Jpeg`; `"notes.txt"`, `"x.png"`, `"02-a.bmp"` → `None`.
   - `apps/desktop/src/app/images.test.ts`
     - `it("should accept PNG, JPEG, GIF and WebP images up to 10 MiB")`
     - `it("should refuse a file that is not one of those images")`
     - `it("should refuse an image over 10 MiB")`
     - `it("should take only the files of a paste or a drop")`
4. End to end
   - `e2e-tests/tests/attachments.spec.js`
     - `images added with a task, an answer and feedback reach its agent and its page`: `scriptAgent({ planning: ['ask'] })`; add `add-due-dates` through the New task dialog with `screenshot.png` (Playwright `setInputFiles` on "Add images", a buffer PNG) and "Add and start planning"; answer the question with `mockup.png` added to the comment; the plan shown under "Review plan" lists `01-screenshot.png` and `02-mockup.png` under "Images"; send feedback with `colours.png`; the next plan lists `03-colours.png`; the task's side shows "Open 01-screenshot.png" … "Open 03-colours.png"; `factory.status('add-due-dates').attachments` has three entries whose files exist.
