## Review

- A gate skips `build`, `test` and `lint` on a clean worktree at the commit of the task's last green gate, and gates plus `factory heavy` share one machine-wide pool of heavy-work slots: a verification round that commits nothing now passes without running the suites (each command reads `skipped: 3f2a1c0 passed the building gate` in `factory gate` and the log), and a second task reaching its gate while another runs waits, showing `"queued_for_slot": true` in `factory status --json`.
- Limit gates plus a `factory heavy <task> -- <command>` wrapper that the agent runs mutation testing through, sharing one pool (decided, Q1 = d), not whole verification sessions.
- The green record lives in its own file next to the task record (`green_gate.json`), not in `task.json`: `factory gate` writes it, and the run's `advance` checks the gate while holding the task's lock, so writing `task.json` from the gate would deadlock on that non-reentrant lock.
- The slot pool is flock'd files in the factory's home (`heavy/slot-<n>.lock`), plus a per-task `queued` lock held while waiting, like the task run locks: it holds across the server, the in-process CLI and `factory heavy`, and is freed when a process dies.
- New public types and ports: `GreenGate`, `GreenGateRepository`, `HeavySlotRepository` (`HeavySlots`, `HeavySlotGuard`); `TaskStatus` gains `green_gate` and `queued_for_slot`; `FactoryConfig::checks_for` splits into declared and command checks.
- Storage: a new optional file per task (`<task_dir>/green_gate.json`; absent = no green gate, so existing tasks need no migration); `server.toml` `[server] heavy_slots` (default 1, 0 refused); public API: `factory heavy`, task view fields `green_gate` and `queued_for_slot`.
- Out of scope: which suites a gate runs; a time cap on mutation testing; changing the shared audit playbooks (rust/audit, typescript/audit) to call `factory heavy`: that lives in sergigp/factory-playbooks, and `prompts/verify.md` tells the agent to use it meanwhile; showing the queue in the desktop app.
- Assumed: "the suites" are the three `[commands]` checks; a skipped command is a passing check with a detail, no new log field; the green gate is recorded from `advance` and `factory gate` alike; the verification brief names the last green gate (building's, unless a later verification gate passed on a newer commit, which is as good for skipping); a gate whose commands are all skipped takes no slot; `factory heavy` always runs locally, reading `heavy_slots` from `server.toml` itself; the in-process CLI does the same for its gates.
- Risks: an agent's `factory gate` or `factory heavy` waiting for a slot spends its session timeout; a toolchain change without a commit is trusted to the old green result; a commit made while a gate runs is not the one recorded (HEAD is read before the commands run).
- Decided while building: a gate that skips its commands keeps the earlier green record, not rewrites it, so the log keeps naming the building gate that ran them (the verification agent's own `factory gate` would otherwise replace it).
- Decided while building: `HeavySlotRepository` also has `try_acquire`, so `factory heavy` knows whether to print the waiting line.
- Decided in verification: `record_green` takes the commit `command_checks` ran on, not the worktree state, and `factory heavy` opens its services through `Api::over(…).open`, like the other commands; the CLI has no in-process path besides `factory heavy`.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Gate, green record and heavy-work slots
---
classDiagram
    class GateChecker
    class GreenGate
    class GreenGateRepository
    class HeavySlotRepository
    class HeavySlotGuard
    class TaskStatusFinder
    class PhaseInstructions
    class HeavyCommand["factory heavy"]
    GateChecker --> GreenGateRepository : find / save
    GateChecker --> HeavySlotRepository : acquire
    GreenGateRepository --> GreenGate
    HeavySlotRepository --> HeavySlotGuard
    TaskStatusFinder --> GreenGateRepository : find
    TaskStatusFinder --> HeavySlotRepository : is_queued
    PhaseInstructions --> GreenGateRepository : find
    HeavyCommand --> HeavySlotRepository : acquire
    classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
    classDef changed fill:#fff1c2,stroke:#b58900,color:#000
    classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000
    cssClass "GreenGate,GreenGateRepository,HeavySlotRepository,HeavySlotGuard,HeavyCommand" new
    cssClass "GateChecker,TaskStatusFinder,PhaseInstructions" changed
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/gate/green_gate.rs
/// The last gate of a task that passed with its build, test and lint
/// commands, and the commit its clean worktree was at.
pub struct GreenGate {
    pub commit: String,
    pub phase: Phase,
    pub at: DateTime<Utc>,
}

impl GreenGate {
    /// Whether the worktree is clean at exactly this commit, so the
    /// commands need not run again.
    pub fn covers(&self, worktree: &WorktreeState) -> bool;
    /// What a command skipped on this gate's commit says, e.g.
    /// `skipped: 3f2a1c0 passed the building gate`.
    pub fn skipped_detail(&self) -> String;
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/file_green_gate_repository.rs
pub trait GreenGateRepository: Send + Sync {
    /// None when the task never passed a gate with commands.
    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<GreenGate>>;
    fn save(&self, slug: &TaskSlug, gate: &GreenGate) -> anyhow::Result<()>;
}

/// `<task_dir>/green_gate.json`, through `json_file`.
pub struct FileGreenGateRepository {
    paths: FactoryPaths,
}
```

```rust
// crates/factory-core/src/infrastructure/shared/heavy_slots.rs
/// The machine's pool of heavy-work slots, shared by every project.
pub trait HeavySlotRepository: Send + Sync {
    /// Takes a free slot, waiting while every slot is held; the task shows
    /// as queued until it has one. Freed when the guard drops or the
    /// process ends.
    fn acquire(&self, slug: &TaskSlug) -> anyhow::Result<HeavySlotGuard>;
    /// Whether a gate or `factory heavy` of the task waits for a slot now.
    fn is_queued(&self, slug: &TaskSlug) -> anyhow::Result<bool>;
}

/// `<factory home>/heavy/slot-<n>.lock` for n in 0..slots, and
/// `<task_dir>/queued.lock` held while the task waits.
pub struct HeavySlots {
    paths: FactoryPaths,
    factory_home: PathBuf,
    slots: usize,
}

pub struct HeavySlotGuard {
    _file: File,
}
```

```rust
// crates/factory-core/src/domain/config/factory_config.rs
// replaces checks_for
pub fn declared_checks_for(&self, phase: Phase, slug: &TaskSlug) -> Vec<Check>;
/// build, test and lint, in building, verification and revise only.
pub fn command_checks_for(&self, phase: Phase, slug: &TaskSlug) -> Vec<Check>;
```

```rust
// crates/factory-core/src/domain/task/task_status.rs
pub struct TaskStatus {
    // … existing fields …
    pub green_gate: Option<GreenGate>,
    pub queued_for_slot: bool,
}
```

```rust
// crates/factory-core/src/wiring.rs
pub trait Wiring: Send + Sync {
    // … existing methods …
    /// How many heavy-work slots the machine's pool has.
    fn heavy_slots(&self) -> usize;
}

impl MachineWiring {
    pub fn with_heavy_slots(self, slots: usize) -> Self;
}
```

```rust
// crates/factory-server/src/server_config.rs
pub struct ServerConfig {
    // … existing fields …
    /// Gates and `factory heavy` runs that may run their commands at once
    /// on the machine. Default 1; 0 refused.
    pub heavy_slots: usize,
}
```

`GateChecker` gains `green_gates: Arc<dyn GreenGateRepository>`, `slots: Arc<dyn HeavySlotRepository>` and `clock: Arc<dyn Clock>`; `PhaseInstructions` and `TaskStatusFinder` gain `green_gates`, and `TaskStatusFinder` `slots`. `Services` exposes `heavy_slots: Arc<dyn HeavySlotRepository>` for `factory heavy`.

## Call Stack

Gate (`factory advance` → `TaskAdvancer::advance_held`, or `factory gate` → `queries::gate`):

1. `GateChecker::check(task)` → per phase, as today, the non-command checks (`questions answered`, `work committed` / `work pushed`, `findings settled`, `comments answered`, `pull request open`) and `run_declared(task, config)` over `config.declared_checks_for(phase, slug)`.
2. `command_checks(task, config)`: `config.command_checks_for(phase, slug)`; empty → nothing. Else `worktrees.find(Worktree::for_task(slug, base))` (HEAD + clean) and `green_gates.find(slug)`:
   - `Some(green)` with `green.covers(&state)` → each command `GateCheck::pass(name, green.skipped_detail())`, no slot taken.
   - otherwise → `let _slot = slots.acquire(slug)?` (waits; `queued.lock` held while waiting), then `check_runner.run(slug, check)` for each, slot dropped after the last.
3. `record_green(task, report, ran_on)`: `command_checks` gives `ran_on`, the HEAD of the clean worktree its commands ran on (none when they were skipped or the worktree was dirty); when the report passed and `ran_on` is set → `green_gates.save(slug, &GreenGate { commit: ran_on, phase: task.phase, at: clock.now() })`.
4. `TaskAdvancer::log_gate` writes the checks, skipped details included, to the task's factory log as today.

`factory heavy <task> -- <program> [args…]` (`cli/heavy.rs`, in-process, never through `FACTORY_SERVER`):

1. `ServerConfig::find(factory_home())?.heavy_slots` → `Api::over(MachineWiring::default().with_heavy_slots(n)).open(&ProjectSelector { directory: cwd, project })`.
2. `services.finder.find(&TaskSlug::new(task)?)?` (fails `not-found` before anything runs).
3. `services.heavy_slots.try_acquire()`, else a waiting line to stderr and `services.heavy_slots.acquire(&slug)` → `std::process::Command::new(program).args(args)` with inherited stdio in the current directory → exit with its status; guard dropped.

Status (`factory status --json`): `TaskStatusFinder::find` → `green_gates.find(slug)` → `TaskStatus.green_gate`; `slots.is_queued(slug)` → `queued_for_slot` → `TaskView { green_gate, queued_for_slot }`; the short status adds a waiting line while queued.

Verification brief: `PhaseInstructions::find` → in `verification`, `green_gates.find(slug)` → `brief(task, green)` adds `Green gate: <commit> (<phase>)` after `Worktree:`.

Slot count: `serve` → `ServerConfig::find` (refuses 0) → `MachineWiring::hosting(agents).with_heavy_slots(config.heavy_slots)`; `factory heavy` builds its own the same way (every other command goes through the server); `Services::wire` builds `HeavySlots::new(paths, wiring.home(), wiring.heavy_slots())`.

## Test Plan

1. Through the entry point

   Gate skips the commands on a green commit (`crates/factory-core/src/api/tests/gate.rs`)
   - `it_should_skip_the_commands_on_the_commit_of_the_last_green_gate`: second `factory gate` at the same clean commit: build, test, lint pass with a detail naming the commit and phase; the fake check runner ran 3 checks in all, not 6.
   - `it_should_run_the_commands_on_a_new_commit`: green at A, worktree at B → commands run.
   - `it_should_run_the_commands_if_the_worktree_has_uncommitted_files`: at the green commit with uncommitted files → commands run, `work committed` fails.
   - `it_should_still_check_findings_on_the_green_commit`: verification at green commit with F2 open → commands skipped, gate fails on `findings settled`.
   - `it_should_still_run_declared_checks_on_the_green_commit`: declared building check runs; commands skipped.
   - `it_should_run_the_commands_if_the_task_has_no_green_gate`: no `green_gate.json` → commands run.

   Green gate recorded (`crates/factory-core/src/api/tests/gate.rs`, `crates/factory-core/src/api/tests/advance.rs`)
   - `it_should_record_the_commit_of_a_passing_gate`: `factory gate` passes in building → green gate is HEAD, `building`, the fake clock's time.
   - `it_should_keep_the_last_green_gate_if_the_gate_fails`: green at A, `test` fails at B → still A.
   - `it_should_record_no_green_gate_for_a_gate_without_commands`: planning gate passes → none.
   - `it_should_pass_a_verification_round_that_commits_nothing_without_running_the_commands` (advance.rs): building advance records the commit, verification `done` with no commit → task in publishing, no further check runs, the logged gate's command details name the commit and `building`.

   Gates wait for a heavy-work slot (`crates/factory-core/src/api/tests/gate.rs`)
   - `it_should_wait_for_a_slot_before_running_the_commands`: one slot held by another task's guard → gate thread blocks; status of its task shows `queued_for_slot` true; dropping the guard lets it finish and `queued_for_slot` turns false (waits on the outcome, never a sleep).
   - `it_should_not_wait_for_a_slot_if_the_commands_are_skipped`: slot held, task at green commit → gate completes.

   Status shows the green gate and the wait (`crates/factory-core/src/api/tests/status.rs`, `crates/factory-cli/src/cli/status.rs`)
   - `it_should_show_the_last_green_gate_in_the_status`: `green_gate` with commit, phase, time; null without one.
   - `it_should_say_a_task_waits_for_a_heavy_work_slot` (cli/status.rs): short status prints the waiting line while queued.

   `factory heavy` (`crates/factory-cli/src/cli/heavy.rs`)
   - `it_should_run_the_command_holding_a_slot`: `sh -c 'exit 0'`-style program runs, exits 0; the slot is free afterwards.
   - `it_should_exit_with_the_status_of_the_command`: program exits 3 → 3, slot free.
   - `it_should_wait_for_a_slot_held_by_another_task`: slot held → program starts only after release; task queued meanwhile.
   - `it_should_fail_to_run_if_the_task_is_missing`: `not-found`, marker file the program would create is absent.

   Verification brief (`crates/factory-core/src/api/tests/instructions.rs`)
   - `it_should_name_the_green_gate_in_the_verification_brief`: line after `Worktree:` names the full commit and `building`.
   - `it_should_leave_the_brief_alone_without_a_green_gate`: verification without one → as before.
   - `it_should_name_no_green_gate_outside_verification`: building with one → no line.
   - `it_should_tell_the_verification_agent_to_run_heavy_commands_through_factory_heavy`: instructions mention `factory heavy`.

   `heavy_slots` in `server.toml` (`crates/factory-server/src/server_config.rs`)
   - `it_should_have_one_heavy_slot_by_default`.
   - `it_should_have_as_many_heavy_slots_as_the_file_says`.
   - `it_should_fail_to_read_zero_heavy_slots`: error names `heavy_slots` and the file.

2. Real adapters

   `FileGreenGateRepository` (`file_green_gate_repository.rs`)
   - `it_should_save_and_find_a_green_gate`.
   - `it_should_find_none_without_a_file`.

   `HeavySlots` (`heavy_slots.rs`)
   - `it_should_give_a_free_slot_at_once`.
   - `it_should_wait_while_every_slot_is_held`: 1 slot; second acquire on another thread blocks, `is_queued` true until the first guard drops, then false.
   - `it_should_give_as_many_slots_as_configured`: 2 slots → two guards at once, a third waits.
   - `it_should_free_a_slot_when_the_guard_drops`.

3. Below the entry point

   `GreenGate` (`green_gate.rs`), supports "Gate skips the commands on a green commit"
   - `it_should_cover_a_clean_worktree_at_its_commit`.
   - `it_should_not_cover_another_commit_or_uncommitted_files`.
