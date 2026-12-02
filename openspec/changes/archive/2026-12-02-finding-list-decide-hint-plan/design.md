# Design

## Review

- Change only the `decide:` hint text, in the finding list view: not the JSON, not `--markdown`.
- Public types and ports: none new or changed.
- CLI text change: `decide:` offers `F<n>=<fix|leave|plan>`. HTTP API and stored files: none.
- Out of scope: the other CLI inconsistencies found during investigation (`finding fixed` wording, `--json --markdown`, `list` text, error codes, `run --follow` dead fallback).
- Assumption: no client parses this line (agents use `--json`; the board uses the HTTP API).
- Check: the ## Test Plan test names are the behaviour contract;
  review those and the final /audit-change result, not the prose below.

## Test Plan

Behaviour tests (CLI, through the in-process client):

1. `it_should_print_the_findings_and_how_to_decide_them` (existing, `crates/factory-cli/src/cli/finding_list.rs`): updated so its last line expects `  decide:  factory answer add-due-dates F3=<fix|leave|plan>`. Fails on the current `<fix|leave>` hint, then passes.
