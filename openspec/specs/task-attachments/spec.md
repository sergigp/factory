# task-attachments Specification

## Purpose
Lets a human give a task images (a screenshot of a bug, a mockup) that the agents planning, building and verifying it can look at next to its description.

## Requirements

### Requirement: Attach an image to a task
The system SHALL attach an image to a task, given its bytes, its media type and the name it was given. The image SHALL be stored as `<project home>/tasks/<slug>/attachments/<name>` under `FACTORY_HOME` and the reply SHALL be `{name, media_type, bytes, path}`, `path` being the file's absolute path. Attaching SHALL NOT change the task's record: not its phase, its `updated_at` nor its history.

#### Scenario: Attach a screenshot
- **WHEN** a human attaches a 5 000-byte PNG named `screenshot.png` to `add-due-dates` in the backlog
- **THEN** the reply is `{"name": "01-screenshot.png", "media_type": "image/png", "bytes": 5000, "path": "<home>/tasks/add-due-dates/attachments/01-screenshot.png"}`
- **AND** that file holds the image's bytes, and the task's record is unchanged

### Requirement: Attachment names
An attachment's name SHALL be `<NN>-<stem>.<ext>`: `NN` the highest number among the task's attachments plus one (from 1), written with at least two digits; `stem` the given name without its folders and extension, in lowercase, every run of characters other than `a`-`z` and `0`-`9` turned into one `-`, `-` trimmed from both ends, cut to 40 characters, or `image` when nothing is left; `ext` from the media type: `png`, `jpg`, `gif` or `webp`.

#### Scenario: Second image
- **WHEN** a task has `01-screenshot.png` and a JPEG named `My Mockup (v2).JPEG` is attached
- **THEN** it is named `02-my-mockup-v2.jpg`

#### Scenario: Pasted image without a usable name
- **WHEN** a PNG named `.png` is attached to a task with no attachments
- **THEN** it is named `01-image.png`

### Requirement: Images allowed
The system SHALL accept the media types `image/png`, `image/jpeg`, `image/gif` and `image/webp`, and images of 1 byte up to 10 MiB (10 485 760 bytes). Anything else SHALL be refused with `invalid-input` and nothing stored.

#### Scenario: Not an image
- **WHEN** a human attaches a body with media type `application/pdf`
- **THEN** the command fails with `invalid-input` "an image must be PNG, JPEG, GIF or WebP, not 'application/pdf'"

#### Scenario: Empty image
- **WHEN** the image has no bytes
- **THEN** the command fails with `invalid-input` "an image must not be empty"

#### Scenario: Image too large
- **WHEN** the image has 10 485 761 bytes
- **THEN** the command fails with `invalid-input` "an image must be at most 10 MiB, not 10485761 bytes"

### Requirement: When an image can be attached
An image SHALL be attached only while the task waits on a human: in `backlog`, in `ready-to-build`, or blocked in any phase that is not terminal. Otherwise the attach SHALL be refused with `illegal-move` "cannot attach images to a task in <phase>" and nothing stored; a task that does not exist SHALL be refused with `not-found`.

#### Scenario: Blocked task and plan to judge
- **WHEN** a human attaches an image to a task blocked in `building`, or to a task in `ready-to-build`
- **THEN** the image is attached

#### Scenario: Agent at work
- **WHEN** a human attaches an image to a task in `planning` that is not blocked
- **THEN** the command fails with `illegal-move` "cannot attach images to a task in planning"

#### Scenario: Closed task
- **WHEN** a human attaches an image to a closed task
- **THEN** the command fails with `illegal-move` "cannot attach images to a task in closed"

### Requirement: Attachments in the task status
The task view that `factory status` answers SHALL have `attachments`, an array of `{name, media_type, bytes, path}` in the order attached, empty when the task has none. Other task views (lists, the replies of commands) SHALL NOT carry `attachments`. Task folders without an `attachments` folder SHALL read as having none.

#### Scenario: Status of a task with images
- **WHEN** an agent runs `factory status add-due-dates --json` on a task with `01-screenshot.png` and `02-mockup.jpg`
- **THEN** `attachments` lists both, in that order, each with its absolute `path`

#### Scenario: Task added before attachments existed
- **WHEN** the task's folder has no `attachments` folder
- **THEN** `attachments` is `[]`

### Requirement: Read an attachment
The system SHALL answer an attachment's bytes and media type by its name. A name the task does not list SHALL be refused with `attachment-not-found` "attachment '<name>' not found for task '<slug>'", so no name leads outside the task's attachments.

#### Scenario: Read an image
- **WHEN** a client reads `01-screenshot.png` of `add-due-dates`
- **THEN** it gets the image's bytes as type `image/png`

#### Scenario: Name outside the attachments
- **WHEN** a client reads `../task.json` of `add-due-dates`
- **THEN** the answer is `attachment-not-found` "attachment '../task.json' not found for task 'add-due-dates'"

### Requirement: Agents are told to look at the images
The factory's planning, building, verification and publishing skills SHALL tell the agent to read the `attachments` of `factory status` and to look at each image as part of the task's input.

#### Scenario: Planning a task with a screenshot
- **WHEN** a planning agent starts on a task with `01-screenshot.png`
- **THEN** its skill tells it to open the file at that attachment's `path` along with the description, the note and the comment

### Requirement: Remove an image of a backlog task
The system SHALL remove an image of a task in `backlog` by its name: its file is deleted and the reply is the attachment as it was, `{name, media_type, bytes, path}`. Removing SHALL NOT change the task's record nor renumber the other images. A task in any other phase SHALL be refused with `illegal-move` "cannot remove images from a task in <phase>"; a name the task does not list with `attachment-not-found` "attachment '<name>' not found for task '<slug>'"; a task that does not exist with `not-found`. Nothing SHALL be removed on a refusal.

#### Scenario: Remove a screenshot
- **WHEN** a human removes `01-screenshot.png` of `add-due-dates`, in the backlog with `01-screenshot.png` and `02-mockup.jpg`
- **THEN** the reply is `01-screenshot.png`'s attachment, the file is gone, `attachments` lists only `02-mockup.jpg`, and the task's record is unchanged

#### Scenario: Next image after a removal
- **WHEN** a task has `02-mockup.jpg` left after `01-screenshot.png` was removed, and a PNG named `bug.png` is attached
- **THEN** it is named `03-bug.png`

#### Scenario: Task past the backlog
- **WHEN** a human removes an image of a task in `planning`
- **THEN** the command fails with `illegal-move` "cannot remove images from a task in planning" and the image stays

#### Scenario: Name outside the attachments
- **WHEN** a human removes `../task.json` of `add-due-dates`
- **THEN** the command fails with `attachment-not-found` "attachment '../task.json' not found for task 'add-due-dates'" and nothing is removed
