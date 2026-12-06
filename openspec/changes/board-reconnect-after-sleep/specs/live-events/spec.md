# Spec Delta

## MODIFIED Requirements

### Requirement: Event stream
`GET /api/v1/events` SHALL answer a Server-Sent Events stream (`text/event-stream`) of every event published from the moment the client connects; earlier events SHALL NOT be replayed. Each event SHALL be an unnamed message whose `data` is `{"project": "<name>", "task": "<slug>" | null, "kind": "<kind>"}`, `kind` being `changed`, `waits-on-human`, `agent-started` or `agent-finished`. The stream SHALL send keep-alive messages (see Keep-alive messages).

#### Scenario: Event after a command
- **WHEN** a client listens to `/api/v1/events` and another client builds task `add-due-dates` of project `repository`
- **THEN** the listener receives `data: {"project":"repository","task":"add-due-dates","kind":"changed"}`

## ADDED Requirements

### Requirement: Keep-alive messages
`GET /api/v1/events` and `GET /api/v1/projects/{p}/tasks/{t}/events` SHALL send, after every 15 seconds without sending anything, a message named `keep-alive` whose data is `keep-alive`, so a client can tell a live stream from a dead one. It SHALL NOT be an event: clients reading only unnamed messages never see it. The log stream SHALL NOT send it.

#### Scenario: Nothing happens
- **WHEN** a client listens to `/api/v1/events` and nothing is published for 15 seconds
- **THEN** the client receives `event: keep-alive` then `data: keep-alive`

#### Scenario: Events keep coming
- **WHEN** an event is published every 10 seconds
- **THEN** the client receives the events and no `keep-alive` message
