## ADDED Requirements

### Requirement: Heavy-work slots
`server.toml`'s `[server]` table SHALL accept `heavy_slots`: how many gates and `factory heavy` runs may run their commands at once on the machine, across every project (see `phase-gates` and `cli`). It SHALL default to 1 when the file or the key is missing. Every factory process that takes a slot (the server, and the CLI when it runs a gate in-process or runs `factory heavy`) SHALL read it from the `server.toml` of the factory's home. `serve` SHALL refuse to start when it is 0, with a message saying no gate would ever run and to give it at least 1.

#### Scenario: Default
- **WHEN** `server.toml` has no `heavy_slots`
- **THEN** one gate or `factory heavy` run at a time runs its commands on the machine

#### Scenario: Configured
- **WHEN** `server.toml` has `[server]` `heavy_slots = 2`
- **THEN** two may run their commands at once, and a third waits

#### Scenario: Zero slots
- **WHEN** `server.toml` has `[server]` `heavy_slots = 0`
- **THEN** `serve` fails, naming `heavy_slots` and the file
