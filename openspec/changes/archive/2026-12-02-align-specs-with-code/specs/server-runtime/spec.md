## MODIFIED Requirements

### Requirement: Server address given to agents
The server SHALL set `FACTORY_SERVER` for every agent it starts to `http://<address>` of itself as reachable from its own machine: the first address it listens on, in listen order, that is a loopback address, taken as is, or an unspecified address, taken as the loopback address of the same family with that port; else the first address it listens on.

#### Scenario: Tailnet and loopback
- **WHEN** the server listens on `100.64.0.1:7777` and `127.0.0.1:7778`
- **THEN** agents get `FACTORY_SERVER=http://127.0.0.1:7778`

#### Scenario: Every interface
- **WHEN** the server listens on `0.0.0.0:7777`, or on `[::]:7777`
- **THEN** agents get `http://127.0.0.1:7777`, or `http://[::1]:7777`

#### Scenario: Every interface listed before loopback
- **WHEN** the server listens on `0.0.0.0:7777` and `127.0.0.1:7778`, in that order
- **THEN** agents get `FACTORY_SERVER=http://127.0.0.1:7777`

#### Scenario: No loopback
- **WHEN** the server listens on `100.64.0.1:7777` and `192.168.1.2:7778`
- **THEN** agents get `FACTORY_SERVER=http://100.64.0.1:7777`
