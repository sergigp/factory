#!/usr/bin/env bash
# Builds the factory from this checkout and replaces the one the systemd user
# service runs: web UI, binary (~/.cargo/bin/factory) and unit file. Builds
# first, so a failed build leaves the running server as it is; then stops the
# service, installs, starts it and waits for it to answer.
#
#     scripts/update-factory.sh
#
# The first time, it also installs and enables the service. Stopping the
# server stops its agents; their work stays and the scheduler starts them
# again (see docs/server.md).
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
bin_dir="${HOME}/.cargo/bin"
unit_dir="${XDG_CONFIG_HOME:-${HOME}/.config}/systemd/user"
unit="factory.service"

step() { printf '\n==> %s\n' "$*"; }

step "building the web UI"
(cd "${repo}/apps/desktop" && npm ci --no-audit --no-fund && npm run build)

step "building factory ($(git -C "${repo}" rev-parse --short HEAD))"
cargo build --manifest-path "${repo}/Cargo.toml" --release --locked -p factory-cli --features web-ui

if systemctl --user is-active --quiet "${unit}"; then
    step "stopping ${unit}"
    systemctl --user stop "${unit}"
fi

step "installing"
install -D -m 755 "${repo}/target/release/factory" "${bin_dir}/factory"
echo "${bin_dir}/factory"
if ! cmp -s "${repo}/deploy/${unit}" "${unit_dir}/${unit}"; then
    install -D -m 644 "${repo}/deploy/${unit}" "${unit_dir}/${unit}"
    echo "${unit_dir}/${unit}"
fi
systemctl --user daemon-reload
systemctl --user enable --quiet "${unit}"

step "starting ${unit}"
systemctl --user start "${unit}"
# The unit waits up to a minute for the tailnet address before the server starts.
for _ in $(seq 90); do
    if "${bin_dir}/factory" scheduler status >/dev/null 2>&1; then
        "${bin_dir}/factory" scheduler status
        exit 0
    fi
    sleep 1
done
echo "factory: the server does not answer; see journalctl --user -u ${unit}" >&2
exit 1
