## MODIFIED Requirements

### Requirement: Serve command
`factory serve` SHALL start the server on this machine and run until it fails or is told to stop. It SHALL take `--listen <ip:port>`, repeatable, defaulting to `127.0.0.1:7777`, and `--allow-all-interfaces`. Before it serves, it SHALL create the factory home (`~/.factory`, or `$FACTORY_HOME`) if it is missing, failing with "could not create <home>" if it cannot; it SHALL NOT create the playbooks directory. Once bound it SHALL print `factory server listening on http://<address>` on standard output for each address. Port 0 SHALL take a free port. An address that cannot be bound SHALL fail with "could not listen on <address>".

#### Scenario: Default address
- **WHEN** `factory serve` is run with no flags
- **THEN** it listens on `127.0.0.1:7777` and prints `factory server listening on http://127.0.0.1:7777`

#### Scenario: Several addresses
- **WHEN** `factory serve --listen 127.0.0.1:7777 --listen 100.64.0.1:7777` is run
- **THEN** it listens on both and prints a line for each

#### Scenario: Fresh machine
- **WHEN** `factory serve` is run and the factory home does not exist
- **THEN** the factory home exists, and `<factory home>/playbooks` does not
