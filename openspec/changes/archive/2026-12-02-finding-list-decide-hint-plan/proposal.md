# Proposal

## Why

`factory finding list` ends with a `decide:` hint that offers only `F<n>=<fix|leave>`, so a human reading it does not learn the third decision, `plan` (the code is right, the plan must change). Every other decision hint (`factory status`'s next step, the `decisions-pending` refusal of `factory answer`) already offers `<fix|leave|plan>`: commit 5e7244a added `plan` and missed this one.

## What Changes

- The `decide:` line of `factory finding list` (text output) offers `F<n>=<fix|leave|plan>` for each finding awaiting a decision.
- JSON output and the `--markdown` report are unchanged. `factory answer` already accepts `plan`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `findings`: the "How to decide" scenario of "Listing findings" offers `plan`.
- `cli`: "Question and finding text" describes the `decide:` line with `<fix|leave|plan>`.

## Impact

- `crates/factory-core/src/views/finding_view.rs` (plain-text rendering of the finding list).
- `crates/factory-cli/src/cli/finding_list.rs` test that pins the printed text.
- No API, JSON, stored-file or board change. Only humans read this line; agents use `--json`.
