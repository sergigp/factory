# Spec Delta

## MODIFIED Requirements

### Requirement: Event stream connection
The app SHALL keep one event stream for all its listeners, open only while something listens, and ignore messages that are not events. A dropped connection SHALL be left to the browser to reconnect; a stream the browser gave up on SHALL be opened again after 5 seconds while something still listens. A stream that receives nothing (no event, no `keep-alive` message, no connection) for 30 seconds SHALL be closed and a new one opened at once.

#### Scenario: Given up
- **WHEN** the browser closes the stream for good while the board listens
- **THEN** the app opens it again 5 seconds later

#### Scenario: Nobody listens
- **WHEN** the last listener stops
- **THEN** the stream is closed and not reopened

#### Scenario: Silent stream
- **WHEN** the board listens and the stream receives nothing for 30 seconds
- **THEN** the app closes it, opens a new one, and reads the board again once it connects

#### Scenario: Keep-alives keep it
- **WHEN** the stream receives a `keep-alive` message every 15 seconds and no event
- **THEN** the app keeps the same stream

## ADDED Requirements

### Requirement: Reconnect on wake
While something listens, the app SHALL close its event stream and open a new one when the page becomes visible and when the browser goes back online, so the board is read again once it connects. A stream waiting to be opened again SHALL be opened at once instead, and only once.

#### Scenario: Mac wakes
- **WHEN** the app's page becomes visible again after the Mac slept
- **THEN** the app opens a new event stream and reads the board again once it connects

#### Scenario: Back online
- **WHEN** the browser goes back online while the board listens
- **THEN** the app opens a new event stream and reads the board again once it connects

#### Scenario: Nobody listens
- **WHEN** the page becomes visible and nothing listens to the event stream
- **THEN** no stream is opened

### Requirement: Read deadline
A read the app sends (a GET request) that is not answered whole within 20 seconds SHALL be abandoned and fail with "the factory server at <address> did not answer in 20 seconds", so later reads of the same view run. Writes SHALL have no deadline.

#### Scenario: Hung read
- **WHEN** the server accepts the board's read and never answers
- **THEN** after 20 seconds the read fails with "the factory server at <address> did not answer in 20 seconds", and the next read of the board is sent

#### Scenario: Slow write
- **WHEN** a move takes the server longer than 20 seconds to answer
- **THEN** the app waits for its answer
