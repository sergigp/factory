#!/usr/bin/env bash
# Runs the desktop app (Tauri, `npm run tauri dev`) from this checkout, with
# hot reload of the front end and a rebuild of the Rust shell on change.
#
#     scripts/run-desktop.sh                       # against the server on this machine
#     scripts/run-desktop.sh --server http://host:7777
#     scripts/run-desktop.sh --fake                # sample board, no server
#
# Installs apps/desktop's node_modules first when missing or older than the
# lockfile. Needs Node 24 (`nvm use`, from .nvmrc), npm and cargo. Without
# --fake, a `factory serve` must be running for the app to show anything.
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
desktop="${repo}/apps/desktop"

usage() { sed -n '2,11p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; }

while [[ $# -gt 0 ]]; do
  case "$1" in
    --server)
      [[ $# -ge 2 ]] || { echo "--server needs an address" >&2; exit 1; }
      export VITE_FACTORY_SERVER="$2"
      shift 2
      ;;
    --fake)
      export VITE_FACTORY=fake
      shift
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      echo "unknown argument: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

missing=()
for tool in node npm cargo; do
  command -v "$tool" >/dev/null 2>&1 || missing+=("$tool")
done
if [[ ${#missing[@]} -gt 0 ]]; then
  echo "missing tools: ${missing[*]}" >&2
  exit 1
fi

if [[ ! -f "${desktop}/node_modules/.package-lock.json" ||
  ! -x "${desktop}/node_modules/.bin/tauri" ||
  "${desktop}/package-lock.json" -nt "${desktop}/node_modules/.package-lock.json" ]]; then
  printf '==> installing apps/desktop dependencies\n'
  # --include=dev: the Tauri CLI is a devDependency, and npm leaves those out
  # when NODE_ENV=production is set in the shell.
  npm --prefix "${desktop}" ci --include=dev --no-audit --no-fund
fi

printf '==> running the desktop app (%s)\n' "$(git -C "${repo}" rev-parse --short HEAD)"
cd "${desktop}"
exec npm run tauri dev
