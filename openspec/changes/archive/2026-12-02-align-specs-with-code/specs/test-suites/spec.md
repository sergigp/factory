## MODIFIED Requirements

### Requirement: Argument errors and help
With no suite flag the script SHALL print `no suite selected: pass --all, --ci or one or more of --lint,` and `--rust, --web-ui, --web, --e2e, --coverage (see --help)` as two lines on stderr and exit 1. An unknown argument SHALL print `unknown argument: <arg> (see --help)` on stderr and exit 1. `-h` or `--help` SHALL print the script's header documentation and exit 0.

#### Scenario: No flag
- **WHEN** the user runs `scripts/run-tests.sh`
- **THEN** the "no suite selected" message is printed on stderr and the exit status is 1

#### Scenario: Unknown flag
- **WHEN** the user runs `scripts/run-tests.sh --bogus`
- **THEN** stderr is `unknown argument: --bogus (see --help)` and the exit status is 1

