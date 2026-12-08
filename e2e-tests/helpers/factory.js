import { execFileSync, spawn } from 'node:child_process'
import { appendFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { createInterface } from 'node:readline'
import { fileURLToPath } from 'node:url'

const FAKES = join(dirname(fileURLToPath(import.meta.url)), '..', 'fakes')
const PROJECT = 'todo-cli'
const PHASES = ['planning', 'building', 'verification', 'publishing', 'revise']
const READY_MS = 30_000
const STOP_MS = 15_000

/** Who the agents' commits are by: the tests need no global git identity. */
const GIT_IDENTITY = {
  GIT_AUTHOR_NAME: 'factory e2e',
  GIT_AUTHOR_EMAIL: 'e2e@example.test',
  GIT_COMMITTER_NAME: 'factory e2e',
  GIT_COMMITTER_EMAIL: 'e2e@example.test',
}

/**
 * A factory of its own in a temp directory: a `todo-cli` repository with
 * one commit on `main`, the factory set up for it through `factory init`
 * and its config, and `factory serve` on a free port of this machine. Its
 * agent is `fakes/agent.mjs` and its `gh` is `fakes/bin/gh`, both driven by
 * files in the state directory.
 */
export async function startFactory() {
  const bin = process.env.FACTORY_BIN
  if (!bin) {
    throw new Error('FACTORY_BIN is not set: build `factory` with `--features web-ui` and point it at the binary')
  }
  const root = mkdtempSync(join(tmpdir(), 'factory-e2e-'))
  const paths = {
    root,
    home: join(root, 'factory-home'),
    repository: join(root, PROJECT),
    state: join(root, 'state'),
    user: join(root, 'user'),
  }
  for (const dir of Object.values(paths)) {
    mkdirSync(dir, { recursive: true })
  }
  const env = {
    ...process.env,
    ...GIT_IDENTITY,
    HOME: paths.user,
    FACTORY_HOME: paths.home,
    E2E_STATE: paths.state,
    PATH: `${join(FAKES, 'bin')}:${process.env.PATH}`,
    GIT_CONFIG_NOSYSTEM: '1',
  }
  delete env.FACTORY_SERVER

  gitIn(paths.repository, env, 'init', '--quiet', '--initial-branch', 'main')
  gitIn(paths.repository, env, 'commit', '--quiet', '--allow-empty', '--message', 'start')
  mkdirSync(join(paths.home, 'playbooks'))
  for (const phase of PHASES) {
    writeFileSync(
      join(paths.home, 'playbooks', `${phase}.md`),
      `---\nname: ${phase}\nphase: ${phase}\n---\n\n# ${phase}\n\nWhatever the e2e agent is scripted to do.\n`,
    )
  }

  const server = await serve(bin, env, join(root, 'server.log'))
  const factory = new Factory(bin, paths, env, server)
  try {
    factory.cliIn(paths.repository, ['init'])
    factory.configure()
  } catch (error) {
    await factory.stop()
    throw error
  }
  return factory
}

class Factory {
  constructor(bin, paths, env, server) {
    this.bin = bin
    this.paths = paths
    this.env = env
    this.server = server
    this.url = server.url
    this.project = PROJECT
  }

  /**
   * The project's config as `factory init` wrote it, with the e2e agent as
   * its command, a playbook for every phase and the checks of each gate:
   * planning's plan must be written, building's and verification's
   * feature must be there.
   */
  configure() {
    const file = join(this.paths.home, PROJECT, 'config.toml')
    const written = readFileSync(file, 'utf8')
    if (!written.includes('command = "claude"')) {
      throw new Error(`factory init wrote an unexpected config:\n${written}`)
    }
    const sections = [
      '[planning]',
      'playbook = "planning"',
      'plan = "plan/{task}"',
      'checks = { "plan written" = "test -f plan/{task}/proposal.md" }',
      '[building]',
      'playbook = "building"',
      '[verification]',
      'playbook = "verification"',
      '[publishing]',
      'playbook = "publishing"',
      '[revise]',
      'playbook = "revise"',
      '[review]',
      'auto_merge = "low"',
      'poll_secs = 1',
      '[commands]',
      'test = "test -f feature.txt"',
    ]
    writeFileSync(
      file,
      `${written.replace('command = "claude"', `command = ${JSON.stringify(join(FAKES, 'agent.mjs'))}`)}\n${sections.join('\n')}\n`,
    )
  }

  /**
   * Points the config's agent at another command, as a user editing it
   * would; `null` puts the e2e agent back.
   */
  useAgentCommand(command) {
    const file = join(this.paths.home, PROJECT, 'config.toml')
    const config = readFileSync(file, 'utf8')
    const line = `command = ${JSON.stringify(command ?? join(FAKES, 'agent.mjs'))}`
    writeFileSync(file, config.replace(/^command = .*$/m, line))
  }

  /**
   * Gives a phase agent settings of its own, as a user adding a
   * `[<phase>.agent]` table to the config would: e.g.
   * `{ model: 'sonnet', mcp_servers: [] }`.
   */
  setPhaseAgent(phase, settings) {
    const file = join(this.paths.home, PROJECT, 'config.toml')
    const keys = Object.entries(settings).map(([key, value]) => `${key} = ${JSON.stringify(value)}`)
    appendFileSync(file, `\n[${phase}.agent]\n${keys.join('\n')}\n`)
  }

  /**
   * Sets how often the factory watches a pull request on its own, as a
   * user editing `[review] poll_secs` would: a long one leaves the watch to
   * the user's moves.
   */
  setReviewPollSecs(secs) {
    const file = join(this.paths.home, PROJECT, 'config.toml')
    writeFileSync(file, readFileSync(file, 'utf8').replace(/^poll_secs = \d+$/m, `poll_secs = ${secs}`))
  }

  /** The arguments the last session of the phase was started with. */
  agentArguments(phase) {
    return JSON.parse(readFileSync(join(this.paths.state, 'arguments', `${phase}.json`), 'utf8'))
  }

  /** The first line of each session log of the task's phase, oldest first, parsed. */
  sessionRecords(slug, phase) {
    const dir = join(this.paths.home, PROJECT, 'tasks', slug, 'logs', 'agents')
    return readdirSync(dir)
      .filter((name) => new RegExp(`^\\d{8}T\\d{6}Z-${phase}(-\\d+)?\\.jsonl$`).test(name))
      .sort()
      .map((name) => JSON.parse(readFileSync(join(dir, name), 'utf8').split('\n')[0]))
  }

  /** Commits a file at `path` on the main checkout's `main`, as a merge would bring it. */
  commitOnMain(path, content) {
    const file = join(this.paths.repository, path)
    mkdirSync(dirname(file), { recursive: true })
    writeFileSync(file, content)
    gitIn(this.paths.repository, this.env, 'add', path)
    gitIn(this.paths.repository, this.env, 'commit', '--quiet', '--message', `add ${path}`)
  }

  /** Runs the command line against this factory's server, on its project. */
  cli(...args) {
    return this.cliIn(this.paths.root, ['--project', PROJECT, ...args])
  }

  /** Runs the command line against this factory's server, from `cwd`. */
  cliIn(cwd, args) {
    return execFileSync(this.bin, args, {
      cwd,
      env: { ...this.env, FACTORY_SERVER: this.url },
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'pipe'],
    })
  }

  /**
   * Moves the task's record `days` days back: its creation, every history
   * entry and its `updated_at`, as if it had all happened that long ago.
   * A task cancelled or closed that way is archived.
   */
  backdate(slug, days) {
    const file = join(this.paths.home, PROJECT, 'tasks', slug, 'task.json')
    const task = JSON.parse(readFileSync(file, 'utf8'))
    const back = (time) => new Date(Date.parse(time) - days * 24 * 60 * 60 * 1000).toISOString()
    writeFileSync(
      file,
      JSON.stringify({
        ...task,
        created_at: back(task.created_at),
        updated_at: back(task.updated_at),
        history: task.history.map((entry) => ({ ...entry, at: back(entry.at) })),
      }),
    )
  }

  /** The task as `factory status --json` shows it. */
  status(slug) {
    return JSON.parse(this.cli('status', slug, '--json'))
  }

  /**
   * What the agent does in the sessions of a phase to come, one behaviour
   * per session, in order: e.g. `{ planning: ['ask', 'plan'] }`. See
   * fakes/agent.mjs for the behaviours.
   */
  scriptAgent(script) {
    mkdirSync(join(this.paths.state, 'agent'), { recursive: true })
    for (const [phase, behaviours] of Object.entries(script)) {
      writeFileSync(join(this.paths.state, 'agent', phase), behaviours.map((line) => `${line}\n`).join(''))
    }
  }

  /** What the title agent answers from now on. */
  scriptTitle(title) {
    writeFileSync(join(this.paths.state, 'title'), `${title}\n`)
  }

  /** Makes the title agent wait before it answers, until `releaseTitle`. */
  holdTitle() {
    writeFileSync(join(this.paths.state, 'title-hold'), '')
  }

  /** Lets a title agent held by `holdTitle` answer. */
  releaseTitle() {
    rmSync(join(this.paths.state, 'title-hold'), { force: true })
  }

  /** Lets an agent that holds (`hold`) in that phase go on. */
  release(phase) {
    writeFileSync(join(this.paths.state, `release-${phase}`), '')
  }

  /** Merges the task's pull request "on GitHub". */
  merge(slug) {
    const file = join(this.paths.state, 'pulls', `${slug}.json`)
    const pull = JSON.parse(readFileSync(file, 'utf8'))
    writeFileSync(file, JSON.stringify({ ...pull, state: 'MERGED' }))
  }

  /** The pull request the fake `gh` keeps for a branch, if any. */
  pullRequest(slug) {
    const file = join(this.paths.state, 'pulls', `${slug}.json`)
    return existsSync(file) ? JSON.parse(readFileSync(file, 'utf8')) : null
  }

  /**
   * A person comments on the task's pull request "on GitHub": inline on
   * `path` and `line` when given, else in its conversation. Returns the
   * comment's id as the factory names it (`r<n>` or `c<n>`).
   */
  comment(slug, { author, body, path, line }) {
    const pull = this.pullRequest(slug)
    const id = pull.next_id ?? 1000
    const comment = { id, user: { login: author, type: 'User' }, body, created_at: new Date().toISOString() }
    const changed = path
      ? { ...pull, inline: [...(pull.inline ?? []), { ...comment, path, line }] }
      : { ...pull, conversation: [...(pull.conversation ?? []), comment] }
    this.savePullRequest(slug, { ...changed, next_id: id + 1 })
    return `${path ? 'r' : 'c'}${id}`
  }

  /** A person approves the task's pull request "on GitHub", at its head. */
  approve(slug, login) {
    const pull = this.pullRequest(slug)
    const head = execFileSync('git', ['rev-parse', `refs/heads/${slug}`], { cwd: this.paths.repository, encoding: 'utf8' }).trim()
    const id = pull.next_id ?? 1000
    const review = { id, user: { login, type: 'User' }, body: '', state: 'APPROVED', commit_id: head, submitted_at: new Date().toISOString() }
    this.savePullRequest(slug, { ...pull, reviews: [...(pull.reviews ?? []), review], next_id: id + 1 })
  }

  /** Pull requests opened from now on have their CI running, until `passCi`. */
  holdCi() {
    writeFileSync(join(this.paths.state, 'ci-running'), '')
  }

  /** The CI of the task's pull request passes. */
  passCi(slug) {
    this.savePullRequest(slug, { ...this.pullRequest(slug), checks: [{ name: 'ci', status: 'COMPLETED', conclusion: 'SUCCESS' }] })
  }

  /** The calls the fake `gh` got, each as its list of arguments, in order. */
  ghCalls() {
    const file = join(this.paths.state, 'gh.log')
    return existsSync(file) ? readFileSync(file, 'utf8').split('\n').filter(Boolean).map((line) => JSON.parse(line)) : []
  }

  savePullRequest(slug, pull) {
    writeFileSync(join(this.paths.state, 'pulls', `${slug}.json`), JSON.stringify(pull))
  }

  /** What the server and the agents said, for a failed test's report. */
  logs() {
    const read = (file) => (existsSync(file) ? readFileSync(file, 'utf8') : '')
    return {
      server: read(join(this.paths.root, 'server.log')),
      agent: read(join(this.paths.state, 'agent.log')),
    }
  }

  /** Stops the server (and its agents with it) and removes the directory. */
  async stop({ keep = false } = {}) {
    await this.server.stop()
    if (!keep) {
      rmSync(this.paths.root, { recursive: true, force: true })
    }
  }
}

/** Starts `factory serve` on a free port and waits until it says where. */
async function serve(bin, env, logFile) {
  const process_ = spawn(bin, ['serve', '--listen', '127.0.0.1:0'], { env, stdio: ['ignore', 'pipe', 'pipe'] })
  const log = []
  const keep = (line) => {
    log.push(line)
    appendFileSync(logFile, `${line}\n`)
  }
  process_.stderr.setEncoding('utf8')
  createInterface({ input: process_.stderr }).on('line', keep)
  const lines = createInterface({ input: process_.stdout })
  const exited = new Promise((resolve) => process_.once('exit', (code, signal) => resolve({ code, signal })))

  const url = await new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(`factory serve did not say where it listens in ${READY_MS} ms`)), READY_MS)
    lines.on('line', (line) => {
      keep(line)
      const found = /listening on (http:\/\/\S+)/.exec(line)
      if (found) {
        clearTimeout(timer)
        resolve(found[1])
      }
    })
    exited.then(({ code, signal }) => {
      clearTimeout(timer)
      reject(new Error(`factory serve exited (${code ?? signal}) before listening:\n${log.join('\n')}`))
    })
  })

  return {
    url,
    async stop() {
      if (process_.exitCode !== null || process_.signalCode !== null) {
        return
      }
      process_.kill('SIGTERM')
      const stopped = await Promise.race([exited, delay(STOP_MS).then(() => null)])
      if (stopped === null) {
        process_.kill('SIGKILL')
        await exited
      }
    },
  }
}

function gitIn(cwd, env, ...args) {
  execFileSync('git', args, { cwd, env, stdio: 'ignore' })
}

function delay(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms))
}
