# factory

A CLI that moves tasks through the phases of a software factory: from an idea in the backlog, through planning, building, verification and publishing, to a pull request it watches through review and merges.

The binary owns the rules: task state, legal moves, gates and round caps. Agents do the work of a phase and report its outcome; the factory checks the gate itself before the task moves. It runs as a server, `factory serve`, that starts a headless agent for each phase of every task waiting on one; the command line, the desktop app and a browser are its clients.

## Requirements

- `git`: every task gets its own worktree and branch.
- [`claude`](https://claude.com/claude-code): each phase's agent is a `claude -p` process.
- [`gh`](https://cli.github.com/), authenticated: pull requests go through it.
- [`openspec`](https://github.com/Fission-AI/OpenSpec): only for the OpenSpec playbooks.

## Install

```bash
cargo install --path crates/factory-cli
```

To also serve the board as a web page at `/`:

```bash
(cd apps/desktop && npm ci && npm run build)
cargo install --locked --path crates/factory-cli --features web-ui
```

To let Claude Code use the CLI for you in any repository, link the `factory` skill:

```bash
ln -sfn "$PWD/skills/factory" ~/.claude/skills/factory
```

## Quick start

```bash
factory serve &                                # the server: runs the agents, every other command talks to it
factory init                                   # create ~/.factory/<project>/config.toml
factory add "Add rate limiting to the API"     # a task in the backlog; --auto-build: build without approving the plan
factory plan add-rate-limiting-api             # an agent plans it, until it waits on you
factory answer add-rate-limiting-api Q1=a      # if it asked
factory build add-rate-limiting-api            # agents build, verify and open the pull request
factory approve add-rate-limiting-api          # if its route is human: the factory then merges it
```

A task is named by its number (`29` or `#29`) or its slug; left out, on a terminal with `fzf`, a picker opens over the open tasks. `factory list --waiting` shows what waits on you, `factory status <task>` the legal next commands, `factory --help` everything else. Commands reach the server at `FACTORY_SERVER`, else `server` in `~/.config/factory/client.toml`, else `http://127.0.0.1:7777`.

## Phases

`backlog` → `planning` → `ready-to-build` (you: `build` or `feedback`) → `building` → `verification` → `publishing` → `review` ⇄ `revise` → `merging` → `closed`. A task can be `cancelled` from any phase before that.

## Configuration

`factory init` writes `~/.factory/<project>/config.toml`. Each agent phase needs a playbook, a markdown file under `~/.factory/playbooks/` (see [factory-playbooks](https://github.com/sergigp/factory-playbooks)); `factory init` and `factory projects` list what a project still misses.

```toml
repository = "/path/to/the/repository"
base_branch = "main"

[planning]
playbook = "typescript/plan"
plan = "openspec/changes/{task}"
checks = { "plan validates" = "openspec validate {task} --type change --no-interactive" }
[building]
playbook = "typescript/build"
[verification]
playbook = "typescript/audit"
[publishing]
playbook = "shared/publish"
[revise]
playbook = "typescript/revise"

[review]
auto_merge = "low"                 # never, low, medium or high
human_paths = ["migrations/**"]
max_rounds = 3

[commands]                         # added to the gates where code may change
build = "cargo build"
test = "cargo test"
lint = "cargo clippy -- -D warnings"

[agent]
command = "claude"
timeout_minutes = 60
# model = "opus"
# effort = "high"

[building.agent]                   # any phase may override [agent]
model = "sonnet"
```

A gate skips `build`, `test` and `lint` on a clean worktree at the commit they last passed on. Projects share the machine: gates, and `factory heavy <task> -- <command>` (how agents run mutation testing and other long, CPU-heavy commands), take one of `heavy_slots` slots and wait when none is free.

The server reads `~/.factory/server.toml` (`max_agents`, `heavy_slots`, default 1, `allowed_hosts`, `allowed_origins`, all under `[server]`). `factory config` shows the configuration in effect.

## Running on a server

On an always-on machine with systemd, reached over [Tailscale](https://tailscale.com):

```bash
claude                                      # log in once (/login)
gh auth login && gh auth setup-git
scripts/update-factory.sh                   # build, install the service and start it; run again to upgrade
sudo loginctl enable-linger "$USER"         # start at boot
ln -s <playbooks library> ~/.factory/playbooks
factory init --repository <path of a clone>
```

It listens on the tailnet address and `127.0.0.1:7777`. Logs: `journalctl --user -u factory -f`. Extra env (`PATH`, `FACTORY_HOME`) goes in `~/.config/factory/factory.env`. To reach it by name (`http://lab:7777`), add the name to `allowed_hosts` in `~/.factory/server.toml`.

From the laptop: `export FACTORY_SERVER=http://<tailnet address>:7777` and `factory --project <repository> list`. From the phone: open that address in a browser.

## Development

```bash
scripts/run-tests.sh --all       # lint, rust, web-ui, web, e2e (--help lists the suites)
scripts/run-desktop.sh           # the desktop app from the checkout
```

The factory's own specs and changes live in `openspec/`.
