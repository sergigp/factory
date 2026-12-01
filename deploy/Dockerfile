# syntax=docker/dockerfile:1

# The factory server with its web UI, and what its agents need: git, gh,
# claude and openspec. Built from the repository's root:
#
#     docker build -f deploy/Dockerfile -t factory:local .
#
# or with `docker compose build` in deploy/, which passes the user's ids.
# A project that needs more (a toolchain, a database client) builds its
# own image on top: see Dockerfile.rust.

# 1. The front end, as Vite builds it.
FROM node:24-bookworm-slim AS web
WORKDIR /src/apps/desktop
COPY apps/desktop/package.json apps/desktop/package-lock.json ./
RUN npm ci
COPY apps/desktop/ ./
RUN npm run build

# 2. The `factory` binary, with that build embedded.
FROM rust:1-bookworm AS build
WORKDIR /src
COPY . .
COPY --from=web /src/apps/desktop/dist apps/desktop/dist
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p factory-cli --features web-ui \
    && cp target/release/factory /usr/local/bin/factory

# 3. What runs on the lab.
FROM node:24-bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl git openssh-client \
    && curl -fsSL https://cli.github.com/packages/githubcli-archive-keyring.gpg \
        -o /usr/share/keyrings/githubcli-archive-keyring.gpg \
    && echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/githubcli-archive-keyring.gpg] https://cli.github.com/packages stable main" \
        > /etc/apt/sources.list.d/github-cli.list \
    && apt-get update \
    && apt-get install -y --no-install-recommends gh \
    && rm -rf /var/lib/apt/lists/*

# The agents' tools, at versions that are named: a rebuild does not change
# them by itself. To upgrade, set CLAUDE_CODE_VERSION or OPENSPEC_VERSION
# (in deploy/.env, with Compose) and build again.
ARG CLAUDE_CODE_VERSION=2.1.333
ARG OPENSPEC_VERSION=2.2.0
RUN npm install -g \
        "@anthropic-ai/claude-code@${CLAUDE_CODE_VERSION}" \
        "@fission-ai/openspec@${OPENSPEC_VERSION}" \
    && npm cache clean --force

# The user the server and its agents run as. Give it the ids of the user
# who owns FACTORY_HOME and the repositories on the host (`id -u`, `id -g`),
# so that what is mounted can be written and what is written there is that
# user's. The ids may be ones the image already has a name for.
ARG FACTORY_UID=1000
ARG FACTORY_GID=1000
RUN userdel --remove node \
    && groupadd --non-unique --gid "${FACTORY_GID}" factory \
    && useradd --non-unique --uid "${FACTORY_UID}" --gid "${FACTORY_GID}" \
        --create-home --shell /bin/bash factory

COPY --from=build /usr/local/bin/factory /usr/local/bin/factory
COPY --chmod=755 deploy/entrypoint.sh /usr/local/bin/factory-entrypoint

# An agent is a fresh process in a container that is replaced, not updated.
ENV DISABLE_AUTOUPDATER=1

USER factory
WORKDIR /home/factory
EXPOSE 7777

# Every interface of the container: which of the host's addresses reach it
# is decided by the ports that are published (see compose.yaml).
ENTRYPOINT ["factory-entrypoint"]
CMD ["factory", "serve", "--listen", "0.0.0.0:7777", "--allow-all-interfaces"]
