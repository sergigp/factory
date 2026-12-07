## MODIFIED Requirements

### Requirement: Attachment routes
The API SHALL have, relative to `/api/v1/projects/{p}/tasks/{t}`: `POST /attachments`, whose body is the image's bytes, whose `Content-Type` header is its media type and whose `name` query is the name it was given (`image` when absent), answering the attachment `{name, media_type, bytes, path}`; `GET /attachments/{name}`, answering the image's bytes with its media type as `Content-Type`; and `DELETE /attachments/{name}`, removing the image of a backlog task and answering the attachment removed `{name, media_type, bytes, path}`. Refusals SHALL be JSON as for every route (see `task-attachments`).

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

#### Scenario: Remove an image
- **WHEN** a client sends `DELETE …/tasks/add-due-dates/attachments/01-screenshot.png` for a backlog task
- **THEN** the answer is 200 with `{"name": "01-screenshot.png", "media_type": "image/png", "bytes": <n>, "path": "<absolute path>"}`
- **AND** a `changed` event is published for the task

#### Scenario: Remove past the backlog
- **WHEN** a client sends `DELETE …/attachments/01-screenshot.png` for a task in planning
- **THEN** the answer is 409 `illegal-move` "cannot remove images from a task in planning"
