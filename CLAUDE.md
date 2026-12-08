# CLAUDE.md

## Running the desktop dev server (`npm run dev:fake`)

Don't start it as a background task (`run_in_background`): when the task is stopped, Claude Code reports it as "failed with exit code 144", which is noise, not a failure. Start it detached in a normal shell call and stop it by port when done:

```bash
cd apps/desktop
curl -s -o /dev/null localhost:5188 && { echo "5188 is taken, pick another port"; exit 1; }
setsid nohup npm run dev:fake -- --port 5188 --strictPort > /tmp/dev-fake-5188.log 2>&1 &
for i in $(seq 1 30); do curl -s -o /dev/null localhost:5188 && break; sleep 0.5; done
# … drive it with the Playwright MCP browser …
fuser -k 5188/tcp
```

- Always stop it at the end, or the server keeps running.
- Stop it by port (`fuser -k <port>/tcp`), never with `pkill -f '…5188…'`: the pattern also matches the shell running that command, so it kills itself and Claude Code reports "exit code 144".
- If it doesn't come up, read the log: a real failure (e.g. port taken with `--strictPort`) exits 1 with the error there.
- Other worktrees' agents run their own dev servers: pick a free port, and only stop a port you started yourself (otherwise you kill their server).
- Stopping `npm` alone leaves `vite` running; stopping by port takes down the process actually serving.
