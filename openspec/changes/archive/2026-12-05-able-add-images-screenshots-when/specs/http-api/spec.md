## MODIFIED Requirements

### Requirement: Reading requests
Request bodies SHALL be JSON, with unknown fields ignored and an empty or all-whitespace body read as `{}`, except the body of `POST …/attachments`, which is the image's bytes. Boolean query parameters (`waiting`, `open`, `follow`) SHALL default to false. A body, query or path segment that cannot be read SHALL be refused with `invalid-input` (400), the message starting with "invalid body: ", "invalid query: " or "invalid path: ". Bodies over 2 MiB SHALL be refused that way, except on `POST …/attachments`, where bodies over 10 MiB SHALL be.

#### Scenario: Missing field
- **WHEN** a client sends `POST /api/v1/projects/-/tasks?directory=<repo>` with `{}`
- **THEN** the answer is 400 `invalid-input` "invalid body: missing field `description` at line 1 column 2"

#### Scenario: Body too large
- **WHEN** a client sends a body of 2 MiB + 1 byte
- **THEN** the answer is 400 `invalid-input` "invalid body: Failed to buffer the request body: length limit exceeded"

#### Scenario: Image body over 2 MiB
- **WHEN** a client posts a PNG of 3 MiB to `…/tasks/add-due-dates/attachments`
- **THEN** it is attached

#### Scenario: Image body too large
- **WHEN** a client posts a body of 10 MiB + 1 byte to `…/tasks/add-due-dates/attachments`
- **THEN** the answer is 400 `invalid-input` "invalid body: Failed to buffer the request body: length limit exceeded"

#### Scenario: Path not UTF-8
- **WHEN** a client sends `GET /api/v1/projects/-/tasks/%ff`
- **THEN** the answer is 400 `invalid-input` "invalid path: Invalid UTF-8 in `task`"

## ADDED Requirements

### Requirement: Attachment routes
The API SHALL have, relative to `/api/v1/projects/{p}/tasks/{t}`: `POST /attachments`, whose body is the image's bytes, whose `Content-Type` header is its media type and whose `name` query is the name it was given (`image` when absent), answering the attachment `{name, media_type, bytes, path}`; and `GET /attachments/{name}`, answering the image's bytes with its media type as `Content-Type`. Refusals SHALL be JSON as for every route (see `task-attachments`).

#### Scenario: Upload a screenshot
- **WHEN** a client posts the bytes of a PNG to `…/tasks/add-due-dates/attachments?name=screenshot.png` with `Content-Type: image/png`
- **THEN** the answer is 200 with `{"name": "01-screenshot.png", "media_type": "image/png", "bytes": <n>, "path": "<absolute path>"}`
- **AND** a `changed` event is published for the task

#### Scenario: Upload without a media type
- **WHEN** a client posts bytes to `…/attachments` with no `Content-Type`
- **THEN** the answer is 400 `invalid-input` "an image must be PNG, JPEG, GIF or WebP, not ''"

#### Scenario: Read an image
- **WHEN** a client sends `GET …/tasks/add-due-dates/attachments/01-screenshot.png`
- **THEN** the answer is 200 with the image's bytes and `Content-Type: image/png`

#### Scenario: Unknown image
- **WHEN** a client sends `GET …/tasks/add-due-dates/attachments/09-nothing.png`
- **THEN** the answer is 404 `attachment-not-found`
