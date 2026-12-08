# Conventions

The conventions a rule checks. Each rule's message says what to do instead; this page says why. The code that already broke a rule when it arrived is its baseline: the rule skips it, and the baseline only shrinks. To move a file out of one, change the code, then remove it from the baseline (the check fails until you do).

The Rust rules that clippy cannot express live in `crates/factory-core/tests/conventions/` and run with `cargo test`; each has its own tests and its baseline in `baselines/<rule>.txt`. The desktop rules are in `apps/desktop/eslint.config.js`, their tests in `apps/desktop/eslint.config.test.js`, and their baselines in `apps/desktop/eslint-suppressions.json` (`npx eslint --prune-suppressions` drops a suppression that no longer applies).

## Rust

### JSON files are kept with `json_file`

A repository that keeps a value as one JSON file reads and writes it with `json_file::read` and `json_file::write_atomically`, never with serde_json by hand.

**Why**: the write goes to a temporary file and is renamed over the old one, so a reader never finds half a file, and every repository says the same thing when a file cannot be read.

Enforced by: cargo test · conventions `json-file-helper`

### The domain refuses with typed errors

The domain's refusals are variants of a `thiserror` enum with `Coded`, never `anyhow!`, `bail!`, `ensure!` or `format_err!`.

**Why**: every refusal reaches the command line and the board with its own `ErrorCode`; an anyhow error reaches them as `internal`.

Enforced by: cargo test · conventions `domain-typed-errors`

### Tests take their fixtures from `test_support`

A test uses factory-core's `test_support` instead of a copy of one of its fixtures (a function with the same name and signature).

**Why**: one fixture per thing, so a change to a task's or a config's shape is made once.

Enforced by: cargo test · conventions `test-support-fixtures`

### Ports live in `infrastructure/`

A port, the trait the domain calls an adapter through, is declared in `crates/factory-core/src/infrastructure/`, next to its adapter. The domain declares only its services' interfaces (`*Api`) and `Coded`.

**Why**: one place to find a port and its adapters, and the domain depends only on the traits it imports.

Enforced by: cargo test · conventions `ports-in-infrastructure`

### Tests wait with `eventually`

A test waits for what must happen with `test_support::eventually`, never with a sleep or a spin of its own. Production code that polls a process or a lock allows the sleep where it is, with its reason.

**Why**: a fixed sleep is too short on a slow machine and a waste on a fast one.

Enforced by: clippy · `disallowed_methods` (`clippy.toml`)

## Desktop app

### Screens take the shell from a context

A screen does not call the system's opener (`openOutside`, `openInEditor`) or a function of `api/settings` or `api/system-notifications` itself. It gets them from what the composition root provides, as it gets the factory (`useFactory`) and the clock (`useClock`). Their types and pure helpers stay importable.

**Why**: the composition root picks the shell, and a test picks its own, as for the factory: no module mocks.

Enforced by: ESLint · `no-restricted-imports`

### Tests act as the user

A test clicks, types, presses keys and hovers with `userEvent`, not `fireEvent`. `fireEvent` stays for what userEvent cannot do: drag, drop, paste, scroll.

Enforced by: ESLint · `no-restricted-properties`
