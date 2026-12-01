#!/bin/sh
# Sets git up for the user of the container, then runs what it is given:
# `factory serve`, unless the container was started with something else.
set -eu

# The repositories are mounted from the host: git refuses one whose owner
# is not the user it runs as, which happens when the ids do not match.
git config --global --replace-all safe.directory '*'

# Who the agents' commits are by.
if [ -n "${GIT_USER_NAME:-}" ]; then
    git config --global user.name "${GIT_USER_NAME}"
fi
if [ -n "${GIT_USER_EMAIL:-}" ]; then
    git config --global user.email "${GIT_USER_EMAIL}"
fi
if [ -z "${GIT_USER_NAME:-}" ] || [ -z "${GIT_USER_EMAIL:-}" ]; then
    echo "factory: GIT_USER_NAME or GIT_USER_EMAIL is not set: git will refuse the agents' commits" >&2
fi

# git pushes and fetches over HTTPS with gh's token (GH_TOKEN).
if ! gh auth setup-git; then
    echo "factory: \`gh auth setup-git\` failed: is GH_TOKEN set? git cannot push to GitHub over HTTPS" >&2
fi

exec "$@"
