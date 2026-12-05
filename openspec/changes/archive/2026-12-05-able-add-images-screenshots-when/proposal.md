# Proposal

## Why

A bug is easiest to explain with a screenshot, and a change to a screen with a mockup. Today a task carries text only, so the planner, builder and verifier never see what the human saw.

## What Changes

- A human can attach **images** (PNG, JPEG, GIF, WebP, at most 10 MiB each) to a task in three moments: when they **add** it, when they **answer** a blocked task, and when they **send a plan back** with feedback. Nothing else changes when an image is attached: the task does not move.
- The factory keeps each image as a file next to the task's record, `tasks/<slug>/attachments/<NN>-<name>.<ext>`, numbered in the order attached (`01-screenshot.png`, `02-mockup.jpg`). Nothing is added to the repository or the pull request. `factory remove` deletes them with the task's folder.
- An image can be attached only while the task waits on a human (in the backlog, with a plan to judge, or blocked): never while an agent works on it, so an agent never meets an image added halfway through its session. Otherwise the attach is refused with `illegal-move`.
- New API routes: `POST /api/v1/projects/{p}/tasks/{t}/attachments?name=<file name>` takes the image's bytes as the body with its `Content-Type`, and answers `{name, media_type, bytes, path}`; `GET …/attachments/{name}` answers the image's bytes with its media type. Only the upload route takes bodies over 2 MiB, up to 10 MiB.
- `factory status` (text and JSON) lists the task's attachments with their absolute paths, so the phase agents, who can already read the task's folder, look at them. The factory skills tell the agents to.
- CLI: `factory add`, `factory answer` and `factory feedback` take `--image <path>`, repeatable. Every image is read and checked before anything is sent; `add` attaches after adding, `answer` and `feedback` attach before the move.
- Board: the New task dialog, the answer forms of a blocked task (questions, or a comment) and the plan's "send it back" form take images by pasting, dropping or picking files, show them as thumbnails that can be removed before sending, and attach them with the move. The task screen shows a task's images beside it, each opening at full size.

## Capabilities

### New Capabilities
- `task-attachments`: images a human attaches to a task: when they can be attached, the formats and size allowed, how they are named and stored, how they are listed for agents and read back.

### Modified Capabilities
- `http-api`: the attachment routes, and the larger body allowed on the upload route.
- `cli`: `--image` on `add`, `answer` and `feedback`; `attachment:` lines in the task view text.
- `desktop-board`: the New task dialog takes images.
- `desktop-task-screen`: the answer and feedback forms take images; the task's images are shown beside it.

## Impact

- `factory-core`: a new `attachment` aggregate (media type, image bytes, stored name, attachment), an attachment repository over the task's folder, an attach service, `Task::ensure_attachable`, a new `Attach` command and `Attachment` query, the task status view (`attachments`), new views and an error code `attachment-not-found`.
- `factory-server`: the two attachment routes, the 10 MiB body limit on the upload route.
- `factory-cli`: `--image` on three verbs, image files read and checked before sending, the HTTP transport sends raw bytes for `Attach`.
- `apps/desktop`: the `Factory` port (`attach`, `attachment`), its HTTP and fake implementations, the moves, a shared image picker, five forms and the task screen's side.
- `e2e-tests`: the fake agent lists the images it sees in its plan; a new spec.
- `skills/`: the factory skills read `attachments`. Docs: README CLI table, `docs/server.md`, `docs/how-it-works.md`.
- No new dependency (axum's `DefaultBodyLimit` and ureq's `send_bytes` are in the crates already used). Existing task folders without `attachments/` read as having none.

```mermaid
---
title: Modules the change touches (green = new, yellow = changed, plain = unchanged caller)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph core[crates/factory-core]
    agg[domain/attachment]:::new
    attacher[services/task_attacher]:::new
    repo[repositories/file_attachment_repository]:::new
    api[api: Attach, Attachment]:::changed
    status[views/task_view status]:::changed
  end
  subgraph server[crates/factory-server]
    routes[http/tasks attach, attachment]:::changed
    factory[factory.rs]
  end
  subgraph cli[crates/factory-cli]
    verbs[add, answer, feedback --image]:::changed
    transport[http_transport]:::changed
  end
  subgraph desktop[apps/desktop]
    port[api: attach, attachment]:::changed
    picker[ImageDrop]:::new
    forms[NewTaskDialog, TaskAside, QuestionsPanel]:::changed
  end
  agents[phase agents via factory status]
  routes --> factory --> api
  verbs --> transport --> routes
  api --> attacher --> repo
  attacher --> agg
  forms --> picker
  forms --> port --> routes
  agents --> status
```

## Evidence

- Screenshots (fake agent): the New task dialog with two pasted/picked images as thumbnails; the task screen's side with the task's images; the plan written by the fake agent listing the images it found.
- A terminal session: `factory add "<description>" --image screenshot.png`, then `factory status <slug>` showing the `attachment:` line and `factory status <slug> --json` with `attachments`.

## Manual checks for the reviewer

- In the desktop app (Tauri window), paste a screenshot copied with the OS screenshot tool into the New task description, and drag an image file from the file manager onto it: both appear as thumbnails and are attached.
