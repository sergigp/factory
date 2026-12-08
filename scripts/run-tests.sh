#!/usr/bin/env bash
# Runs the test suites, the same way locally and in CI:
#   --lint       static checks: Rust formatting and clippy (every target and
#                feature), shellcheck over scripts/, the desktop app's
#                typecheck and lint
#   --rust       the Rust tests (`cargo test`, the default members: the
#                core, the server and the command line, not the Tauri crate)
#   --web-ui     the server's tests with the board embedded (`cargo test -p
#                factory-server --features web-ui`), over a fresh front-end
#                build
#   --web        the desktop app's tests (Vitest, over the fake factory)
#   --e2e        against a `factory` built with the web UI: the desktop app's
#                contract suite (its HTTP factory against the real server,
#                the same scenarios its fake passes in --web), then the
#                end-to-end suite (e2e-tests/, Playwright); skipped while
#                there is no e2e suite
#   --coverage   coverage: `cargo llvm-cov` over the workspace but the Tauri
#                crate, and Vitest's
#                when @vitest/coverage-v8 is installed (needs cargo-llvm-cov)
#   --all        every suite above but --coverage
#   --ci         what CI runs: lint, rust, web-ui, web and e2e, with CI=true
#
# Usage: scripts/run-tests.sh <suite flag>...
#
# At least one suite flag is required; they combine (e.g. `--lint --rust`).
# Tools (cargo, npm, shellcheck, …) must be installed and are checked before
# anything runs, every missing one listed at once; what the repo itself can
# produce (apps/desktop's and e2e-tests/' node_modules, the front-end build in
# apps/desktop/dist) is installed or built when missing or stale, so a fresh
# worktree runs as is. It first prints what will run. Each phase's output goes
# to a log, not the terminal: a progress line while it runs, its time and
# tests after, and when it fails just the failing tests (the logs are kept,
# their directory printed).
#
# Environment:
#   TEST_LOG_DIR   where the phases' logs go (created if missing, never
#                  removed); by default a temp directory, removed when the
#                  run passes
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DESKTOP="$REPO_ROOT/apps/desktop"
E2E="$REPO_ROOT/e2e-tests"
ALL_SUITES=(lint rust web-ui web e2e coverage)

usage() {
  sed -n '2,/^set -euo/p' "${BASH_SOURCE[0]}" | sed '$d' | sed 's/^# \{0,1\}//'
}

CI_MODE=false
REQUESTED=()
while [[ $# -gt 0 ]]; do
  case "$1" in
    --lint | --rust | --web-ui | --web | --e2e | --coverage)
      REQUESTED+=("${1#--}")
      shift
      ;;
    --all)
      REQUESTED+=(lint rust web-ui web e2e)
      shift
      ;;
    --ci)
      CI_MODE=true
      REQUESTED+=(lint rust web-ui web e2e)
      shift
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      echo "unknown argument: $1 (see --help)" >&2
      exit 1
      ;;
  esac
done

if [[ ${#REQUESTED[@]} -eq 0 ]]; then
  echo "no suite selected: pass --all, --ci or one or more of --lint," >&2
  echo "--rust, --web-ui, --web, --e2e, --coverage (see --help)" >&2
  exit 1
fi

# Only --ci sets CI (Playwright retries and forbids `.only` with it, …),
# whatever CI the caller's shell has.
if [[ "$CI_MODE" == true ]]; then
  export CI=true
else
  unset CI
fi

# These suites need a development environment, whatever the caller's shell
# has: NODE_ENV=production leaves the devDependencies out of an install.
unset NODE_ENV

step() {
  echo
  echo "==> $*"
}

# Every phase's output, kept when the run fails.
if [[ -n "${TEST_LOG_DIR:-}" ]]; then
  mkdir -p "$TEST_LOG_DIR"
  LOG_DIR="$(cd "$TEST_LOG_DIR" && pwd)"
  KEEP_LOG_DIR=true
else
  LOG_DIR="$(mktemp -d "${TMPDIR:-/tmp}/factory-tests.XXXXXX")"
  KEEP_LOG_DIR=false
fi
SCRIPT_START=$(date +%s)
INTERACTIVE=false
if [[ -t 1 ]]; then
  INTERACTIVE=true
fi

SUITE=""
PHASE_NAME=""
PHASE_KIND=""
PHASE_LOG=""
PHASE_START=0
TICKER_PID=""

# Runs a phase: `run_phase <name> <kind> <command>...`, the command's output
# going to the phase's log. The kind (vitest, cargo, cargo-build, llvm-cov,
# playwright, plain) says how to show its progress and pick out its tests. A
# failing command exits the script, whose EXIT trap reports the phase still
# open as the failed one.
run_phase() {
  PHASE_NAME="$1"
  PHASE_KIND="$2"
  shift 2
  PHASE_LOG="$LOG_DIR/$(printf '%s' "$SUITE $PHASE_NAME" | tr -cs 'A-Za-z0-9' '-' | sed 's/-$//').log"
  PHASE_START=$(date +%s)
  if [[ "$INTERACTIVE" == true ]]; then
    ticker &
    TICKER_PID=$!
  else
    echo "  … $PHASE_NAME"
  fi
  "$@" >"$PHASE_LOG" 2>&1
  stop_ticker
  phase_line "✓" "$(phase_tests)"
  PHASE_NAME=""
}

# A phase that has nothing to run: `skip_phase <name> <why>`.
skip_phase() {
  printf '  - %-24s %7s  skipped: %s\n' "$1" "" "$2"
}

# Reports the open phase, if any, as failed, with its failing tests.
phase_fail_open() {
  if [[ -z "$PHASE_NAME" ]]; then
    return
  fi
  stop_ticker
  phase_line "✗" "FAILED"
  print_failures
  echo "    full output: $PHASE_LOG"
  PHASE_NAME=""
}

phase_line() {
  local mark="$1" detail="$2"
  if [[ "$INTERACTIVE" == true ]]; then
    case "$mark" in
      ✓) mark=$'\033[32m✓\033[0m' ;;
      ✗) mark=$'\033[31m✗\033[0m' ;;
    esac
  fi
  printf '  %s %-24s %7s  %s\n' "$mark" "$PHASE_NAME" "$(duration $(($(date +%s) - PHASE_START)))" "$detail"
}

# The progress line, redrawn while a phase runs on a terminal.
ticker() {
  set +e
  local frames=(⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏) i=0
  while true; do
    printf '\r\033[K  %s %-24s %7s  %s' "${frames[i++ % 10]}" "$PHASE_NAME" \
      "$(duration $(($(date +%s) - PHASE_START)))" "$(phase_progress)"
    sleep 0.5
  done
}

stop_ticker() {
  if [[ -n "$TICKER_PID" ]]; then
    kill "$TICKER_PID" 2>/dev/null || true
    wait "$TICKER_PID" 2>/dev/null || true
    TICKER_PID=""
    printf '\r\033[K'
  fi
}

strip_colors() {
  sed $'s/\x1b\\[[0-9;]*[A-Za-z]//g' "$@"
}

# How far the open phase got, from its log so far.
phase_progress() {
  case "$PHASE_KIND" in
    vitest)
      strip_colors "$PHASE_LOG" | awk '/^ *[✓❯×↓] .*\([0-9]+ tests?/ {
          match($0, /\([0-9]+ tests?/); n += substr($0, RSTART + 1, RLENGTH - 1) + 0
        }
        END { if (n) printf "%d tests", n }'
      ;;
    cargo | cargo-build | llvm-cov)
      local finished
      finished=$(grep -cE '^test .* \.\.\. ' "$PHASE_LOG" || true)
      if ((finished > 0)); then
        echo "$finished tests"
      elif grep -qE '^ *(Compiling|Checking) ' "$PHASE_LOG"; then
        echo "compiling"
      fi
      ;;
    playwright)
      strip_colors "$PHASE_LOG" | awk '
        /Running [0-9]+ tests? using/ { total += $2 }
        /^ +[✓✘-] +[0-9]+ / { done++ }
        END { if (total) printf "%d/%d tests", done, total }'
      ;;
  esac
}

# The open phase's test counts, from its finished log.
phase_tests() {
  case "$PHASE_KIND" in
    vitest) count_vitest "$PHASE_LOG" ;;
    cargo) count_cargo "$PHASE_LOG" ;;
    playwright) count_playwright "$PHASE_LOG" ;;
    llvm-cov) coverage_totals "$PHASE_LOG" ;;
  esac
}

# The covered share of lines, functions and regions, from `cargo llvm-cov
# --summary-only`'s TOTAL row (Regions, Missed, Cover, Functions, Missed,
# Executed, Lines, Missed, Cover, ...).
coverage_totals() {
  strip_colors "$1" | awk '/^TOTAL / { printf "lines %s, functions %s, regions %s", $10, $7, $4 }'
}

# "73 passed" from Vitest's closing "Tests  73 passed (73)".
count_vitest() {
  strip_colors "$1" | sed -nE 's/^ *Tests +(.*) \([0-9]+\) *$/\1/p' | tail -1
}

# Every cargo test binary's "test result:" line's passed tests, added up.
count_cargo() {
  strip_colors "$1" | awk '/^test result:/ {
      for (i = 1; i <= NF; i++) if ($(i + 1) ~ /^passed/) passed += $i
    }
    END { printf "%d passed", passed }'
}

# Playwright's closing counts ("65 passed (1.4m)", "1 flaky", ...) of every
# run in the log, added up per kind.
count_playwright() {
  strip_colors "$@" | awk '/^ +[0-9]+ (passed|failed|flaky|skipped|did not run)/ {
      n = $1; $1 = ""; sub(/^ /, ""); sub(/ \(.*\)$/, ""); count[$0] += n
      if (!($0 in seen)) { seen[$0] = 1; order[++kinds] = $0 }
    }
    END { for (i = 1; i <= kinds; i++) printf "%s%d %s", (i > 1 ? ", " : ""), count[order[i]], order[i] }'
}

# The failed phase's failing tests, each with its error's first lines. When
# none can be picked out (a compile error, lint, a failed install...), the log
# from its first error, or its tail.
print_failures() {
  local failures=""
  case "$PHASE_KIND" in
    vitest)
      failures=$(strip_colors "$PHASE_LOG" | awk '
        /^ *FAIL / { sub(/^ *FAIL +/, ""); print "    ✗ " $0; want = 1; next }
        want && NF && !/⎯/ { sub(/^ +/, ""); print "        " $0; want = 0 }')
      ;;
    cargo | llvm-cov)
      failures=$(strip_colors "$PHASE_LOG" | awk '
        /^---- .* stdout ----$/ { print "    ✗ " $2; block = 1; lines = -1; next }
        /^failures:$/ { block = 0 }
        block && /panicked at|^Error: / { lines = 0 }
        block && lines >= 0 && lines < 8 && NF && !/^note: run with/ { print "        " $0; lines++ }')
      ;;
    playwright)
      failures=$(strip_colors "$PHASE_LOG" | awk '
        /^ +[0-9]+\) \[/ { sub(/^ +[0-9]+\) /, ""); sub(/ *─+ *$/, ""); print "    ✗ " $0; want = 1; next }
        want && /Error/ { sub(/^ +/, ""); print "        " $0; want = 0 }')
      ;;
  esac
  if [[ -n "$failures" ]]; then
    echo "$failures"
    return
  fi
  local cleaned
  cleaned=$(strip_colors "$PHASE_LOG" | grep -vE '^ *(Compiling|Checking|Downloading|Downloaded|Blocking|Updating|Locking|Finished) ' || true)
  if grep -qE '^error' <<<"$cleaned"; then
    sed -n '/^error/,$p' <<<"$cleaned" | head -60 | sed 's/^/    /'
  else
    tail -40 <<<"$cleaned" | sed 's/^/    /'
  fi
}

duration() {
  local seconds="$1"
  if ((seconds < 60)); then
    echo "${seconds}s"
  else
    printf '%dm%02ds\n' $((seconds / 60)) $((seconds % 60))
  fi
}

finish() {
  local exit_code=$?
  phase_fail_open
  local total
  total=$(duration $(($(date +%s) - SCRIPT_START)))
  if [[ $exit_code -eq 0 ]]; then
    if [[ "$KEEP_LOG_DIR" == false ]]; then
      rm -rf "$LOG_DIR"
    fi
    step "all selected suites passed ($total)"
  elif [[ "$KEEP_LOG_DIR" == false && -z "$(ls -A "$LOG_DIR")" ]]; then
    rm -rf "$LOG_DIR"
  else
    step "failed (exit $exit_code, $total); logs in $LOG_DIR"
  fi
  exit $exit_code
}
trap finish EXIT

selected() {
  [[ " ${REQUESTED[*]} " == *" $1 "* ]]
}

# Whether any of the given suites is selected.
any_selected() {
  local suite
  for suite in "$@"; do
    if selected "$suite"; then
      return 0
    fi
  done
  return 1
}

has_e2e_suite() {
  [[ -f "$E2E/package.json" ]]
}

# Whether the package in a directory declares an npm script:
# `has_npm_script <dir> <name>`.
has_npm_script() {
  node -e 'process.exit(require(process.argv[1]).scripts?.[process.argv[2]] ? 0 : 1)' \
    "$1/package.json" "$2"
}

# The tools the selected suites need, all checked before any runs, so a
# missing one doesn't fail the run halfway. Every problem is listed at once.
# What the repo can produce itself is left to `prepare`.
check_dependencies() {
  local missing=()
  need_command() {
    if ! command -v "$1" >/dev/null; then
      missing+=("$1 not found on PATH${2:+ ($2)}")
    fi
  }
  need_command cargo
  # Every suite needs the front end: clippy and the web-ui tests embed its
  # build, the others run it.
  if any_selected lint web-ui web e2e coverage; then
    need_command node
    need_command npm
  fi
  if selected lint; then
    need_command shellcheck
    if ! cargo fmt --version >/dev/null 2>&1; then
      missing+=("rustfmt not installed (rustup component add rustfmt)")
    fi
    if ! cargo clippy --version >/dev/null 2>&1; then
      missing+=("clippy not installed (rustup component add clippy)")
    fi
  fi
  if selected coverage; then
    need_command cargo-llvm-cov "cargo install cargo-llvm-cov"
  fi
  if [[ ${#missing[@]} -gt 0 ]]; then
    step "missing dependencies"
    printf '  ✗ %s\n' "${missing[@]}"
    exit 1
  fi
}

# A package's node_modules needs (re)installing when it is missing, older
# than the lockfile (`npm ci` writes node_modules/.package-lock.json), or
# lacking a dependency, e.g. the devDependencies an install under
# NODE_ENV=production leaves out.
node_modules_stale() {
  local dir="$1"
  [[ ! -f "$dir/node_modules/.package-lock.json" ||
    "$dir/package-lock.json" -nt "$dir/node_modules/.package-lock.json" ]] ||
    ! npm --prefix "$dir" ls --include=dev --depth=0 >/dev/null 2>&1
}

# The front-end build needs (re)building when it is missing, or older than
# any of its sources.
desktop_build_stale() {
  local built="$DESKTOP/dist/index.html"
  [[ ! -f "$built" ]] || [[ -n "$(find "$DESKTOP/src" "$DESKTOP/index.html" \
    "$DESKTOP/package-lock.json" "$DESKTOP/vite.config.ts" "$DESKTOP"/tsconfig*.json \
    -newer "$built" -print 2>/dev/null | head -1)" ]]
}

# Installs and builds what the selected suites need from the repo itself, so
# a fresh worktree (where none of it exists, it's all gitignored) runs as is.
# Each piece is skipped when already in place.
prepare() {
  local desktop_install=false desktop_build=false e2e_install=false
  if any_selected lint web-ui web e2e coverage && node_modules_stale "$DESKTOP"; then
    desktop_install=true
  fi
  # clippy (every feature) and the web-ui tests and binary embed the build.
  if any_selected lint web-ui e2e && { [[ "$desktop_install" == true ]] || desktop_build_stale; }; then
    desktop_build=true
  fi
  if selected e2e && has_e2e_suite && node_modules_stale "$E2E"; then
    e2e_install=true
  fi
  if [[ "$desktop_install" == false && "$desktop_build" == false && "$e2e_install" == false ]]; then
    return
  fi
  step "setup"
  SUITE="setup"
  if [[ "$desktop_install" == true ]]; then
    run_phase "desktop dependencies" plain npm --prefix "$DESKTOP" ci --include=dev
  fi
  if [[ "$desktop_build" == true ]]; then
    run_phase "front-end build" plain npm --prefix "$DESKTOP" run build
  fi
  if [[ "$e2e_install" == true ]]; then
    run_phase "e2e dependencies" plain npm --prefix "$E2E" ci --include=dev
  fi
  SUITE=""
}

# What is about to run.
print_plan() {
  local run=() skipped=() suite
  for suite in "${ALL_SUITES[@]}"; do
    if selected "$suite"; then run+=("$suite"); else skipped+=("$suite"); fi
  done
  step "plan"
  printf '  %-10s %s\n' "suites" "${run[*]}${skipped[*]:+ (skipped: ${skipped[*]})}"
  printf '  %-10s %s\n' "CI mode" "$([[ "$CI_MODE" == true ]] && echo on || echo "off (--ci sets CI=true)")"
  printf '  %-10s %s\n' "logs" "$LOG_DIR"
}

# An npm script of the desktop app, skipped while it doesn't declare it.
run_desktop_script() {
  local name="$1" script="$2"
  if has_npm_script "$DESKTOP" "$script"; then
    run_phase "$name" plain npm --prefix "$DESKTOP" run "$script"
  else
    skip_phase "$name" "no $script script"
  fi
}

run_lint() {
  step "lint"
  run_phase "Rust formatting" plain cargo fmt --all -- --check
  run_phase "clippy" cargo-build cargo clippy --all-targets --all-features --locked -- -D warnings
  run_phase "shellcheck" plain shellcheck "$REPO_ROOT"/scripts/*.sh
  run_desktop_script "desktop typecheck" typecheck
  run_desktop_script "desktop lint" lint
}

run_rust() {
  step "Rust tests"
  run_phase "tests" cargo cargo test --locked
}

# The server's tests with the front-end build embedded and served at `/`;
# `prepare` has built it.
run_web_ui() {
  step "web UI tests"
  run_phase "tests" cargo cargo test --locked -p factory-server --features web-ui
}

run_web() {
  step "desktop tests"
  # Vitest's default reporter lists each test file as it finishes (others,
  # picked when it detects an agent or CI, only the failing ones), which the
  # progress line counts.
  run_phase "tests" vitest npm --prefix "$DESKTOP" test -- --reporter=default
}

# The desktop app's contract suite, then the Playwright suite, against the
# real binary with the board embedded; both start it from FACTORY_BIN (with
# e2e-tests/helpers/factory.js).
run_e2e() {
  step "end-to-end"
  if ! has_e2e_suite; then
    skip_phase "suite" "no e2e suite yet"
    return
  fi
  run_phase "factory build" cargo-build cargo build --locked -p factory-cli --features web-ui
  export FACTORY_BIN="$REPO_ROOT/target/debug/factory"
  run_phase "contract suite" vitest npm --prefix "$DESKTOP" test -- --reporter=default src/api/http-factory.contract.test.ts
  run_phase "suite" playwright npm --prefix "$E2E" test
}

# The Tauri crate is left out, as from `cargo test`: it needs the system's
# WebView and D-Bus libraries, and its code is a thin shell over the front end.
run_coverage() {
  step "coverage"
  run_phase "Rust" llvm-cov cargo llvm-cov --locked --workspace --exclude factory-desktop --summary-only
  if [[ -d "$DESKTOP/node_modules/@vitest/coverage-v8" ]]; then
    run_phase "desktop" vitest npm --prefix "$DESKTOP" test -- --reporter=default --coverage
  else
    skip_phase "desktop" "@vitest/coverage-v8 isn't installed"
  fi
}

cd "$REPO_ROOT"
check_dependencies
print_plan
prepare
for suite in "${ALL_SUITES[@]}"; do
  if selected "$suite"; then
    SUITE="$suite"
    case "$suite" in
      lint) run_lint ;;
      rust) run_rust ;;
      web-ui) run_web_ui ;;
      web) run_web ;;
      e2e) run_e2e ;;
      coverage) run_coverage ;;
    esac
  fi
done
