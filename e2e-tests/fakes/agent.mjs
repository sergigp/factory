#!/usr/bin/env node
// The agent the factory starts for each phase, in the place of `claude -p`.
// It is started in the task's worktree and acts as a real one would, through
// the command line against the server that started it (FACTORY_SERVER): it
// reads its task, does the phase's work in the worktree and reports.
//
// What it does is up to the test: `$E2E_STATE/agent/<phase>` holds one
// behaviour per line, and each session of that phase takes the first one
// (see `scriptAgent` in helpers/factory.js). With none left it does the
// phase's work and reports done. Every session is logged to
// `$E2E_STATE/agent.log`.

import { execFileSync } from 'node:child_process'
import { appendFileSync, existsSync, mkdirSync, readFileSync, unlinkSync, writeFileSync, writeSync } from 'node:fs'
import { join } from 'node:path'

const STATE = process.env.E2E_STATE
if (!STATE) {
  console.error('E2E_STATE is not set')
  process.exit(2)
}
const HOLD_MS = 60_000

// The title agent: started as `--print <prompt> --output-format text`, in no
// worktree. It answers what `$E2E_STATE/title` holds (see `scriptTitle` in
// helpers/factory.js), and fails when nothing is scripted. While
// `$E2E_STATE/title-hold` exists (see `holdTitle`) it waits before answering.
if (process.argv[4] === '--output-format' && process.argv[5] === 'text') {
  const until = Date.now() + HOLD_MS
  while (existsSync(join(STATE, 'title-hold')) && Date.now() < until) {
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 50)
  }
  const title = join(STATE, 'title')
  if (!existsSync(title)) {
    process.exit(1)
  }
  process.stdout.write(readFileSync(title, 'utf8'))
  process.exit(0)
}

const slug = git('rev-parse', '--abbrev-ref', 'HEAD')
const task = JSON.parse(factory('status', slug, '--json'))
const phase = task.phase

// The arguments the factory started the phase's last session with (see
// `agentArguments` in helpers/factory.js).
mkdirSync(join(STATE, 'arguments'), { recursive: true })
writeFileSync(join(STATE, 'arguments', `${phase}.json`), JSON.stringify(process.argv.slice(2)))

// What \`rich-plan\` adds to the plan.
const RICH_PLAN = `
## Where it changes

| Module | Change |
| --- | --- |
| domain | new |
| server | changed |

## Diagrams

\`\`\`mermaid
---
title: Modules touched
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  subgraph core[packages/domain]
    theme[settings/theme.ts]:::new
  end
  theme --> router[http/settings.ts]
\`\`\`

\`\`\`mermaid
flowchat LR
  a --> b
\`\`\`

\`\`\`mermaid
---
title: Untrusted labels
---
flowchart LR
  bad["<img src=x onerror=window.__pwned=1>"] --> linked[elsewhere]
  click linked "https://example.com/elsewhere"
\`\`\`
`

// The tasks of the task list \`plan-with-tasks\` writes.
const TASKS = ['Store the due date', 'Show it in the list', 'Refuse a bad date']

const behaviours = {
  planning: {
    // One question with two options, then the task waits on a human.
    ask() {
      factory(
        'question', 'add', slug,
        '--question', 'Where should due dates be stored?',
        '--context', 'It decides the migration.',
        '--option', 'In the task file',
        '--option', 'In a table of their own',
        '--recommendation', 'a',
      )
      factory('report', slug, 'needs-human', '--reason', 'one question to answer')
    },
    // The plan, with the answers it was given, committed.
    plan() {
      writePlan('')
    },
    // The plan with what the board draws: a table, diagrams, one of them broken,
    // one with markup in a label and one with a link.
    'rich-plan'() {
      writePlan(RICH_PLAN)
    },
    // The plan as a change is read: a proposal, a design and a task list of
    // three open tasks.
    'plan-with-tasks'() {
      writePlan('', {
        'design.md': `# Design of ${slug}\n\n## Review\n\n- Store the due date on the task.\n`,
        'tasks.md': `## Tasks\n\n${TASKS.map((name) => `- [ ] ${name}`).join('\n')}\n`,
      })
    },
    // Says it is done without writing the plan: the gate must catch it.
    'skip-plan'() {
      factory('report', slug, 'done')
    },
  },
  building: {
    build() {
      writeFileSync('feature.txt', `${task.description}\n`)
      commit(`build ${slug}`)
      factory('report', slug, 'done')
    },
    // Says Claude's five-hour usage is 64%, resetting in two hours, ticks the
    // first task of the plan's task list and commits, holds until the test
    // releases it, then ticks the rest, builds, commits and reports.
    'tick-and-hold'() {
      printUsage(0.64, Math.floor(Date.now() / 1000) + 2 * 3600)
      const list = join('plan', slug, 'tasks.md')
      tick(list, 1)
      commit(`tick the first task of ${slug}`)
      hold(phase)
      tick(list, TASKS.length)
      writeFileSync('feature.txt', `${task.description}\n`)
      commit(`build ${slug}`)
      factory('report', slug, 'done')
    },
  },
  verification: {
    // A finding only a human can decide on, then the task waits on one.
    finding() {
      factory(
        'finding', 'add', slug,
        '--severity', 'medium',
        '--category', 'correctness',
        '--location', 'feature.txt:1',
        '--summary', 'Due dates in the past are accepted',
        '--status', 'needs-decision',
        '--risk', 'A task can be created already overdue.',
        '--recommendation', 'leave',
      )
      factory('report', slug, 'needs-human', '--reason', 'one finding to decide')
    },
    // Fixes what a human decided to fix and amends the plan for what they
    // decided to amend, then reports done; a finding the
    // plan must answer sends the task back to planning instead.
    verify() {
      const listed = JSON.parse(factory('finding', 'list', slug, '--json'))
      const findings = Array.isArray(listed) ? listed : listed.findings ?? []
      const gaps = findings.filter((finding) => finding.status === 'plan-gap')
      if (gaps.length > 0) {
        factory('report', slug, 'plan-gap', '--reason', `the plan must answer: ${gaps.map((gap) => gap.summary).join('; ')}`)
        return
      }
      const toFix = findings.filter((finding) => finding.status === 'to-fix')
      if (toFix.length > 0) {
        appendFileSync('feature.txt', 'Due dates in the past are refused.\n')
        commit(`fix ${toFix.map((finding) => finding.id).join(', ')}`)
        factory('finding', 'fixed', slug, ...toFix.map((finding) => finding.id))
      }
      const toAmend = findings.filter((finding) => finding.status === 'to-amend')
      if (toAmend.length > 0) {
        appendFileSync(join('plan', slug, 'proposal.md'), '\nDecided in verification: past due dates are accepted.\n')
        commit(`amend the plan for ${toAmend.map((finding) => finding.id).join(', ')}`)
        factory('finding', 'fixed', slug, ...toAmend.map((finding) => finding.id))
      }
      factory('report', slug, 'done')
    },
  },
  publishing: {
    // Opens the pull request and reports it low: it may merge alone.
    publish() {
      openPullRequest()
      factory('report', slug, 'done', '--complexity', 'low', '--complexity-reason', 'one file')
    },
    // Opens the pull request and reports it medium: it needs a person.
    'publish-medium'() {
      openPullRequest()
      factory('report', slug, 'done', '--complexity', 'medium', '--complexity-reason', 'a new table')
    },
  },
  revise: {
    // Answers every comment handed to it, done, commits and reports low.
    revise() {
      const { comments } = JSON.parse(factory('comments', slug, '--json'))
      const handed = comments.filter((comment) => comment.round !== undefined && comment.outcome === undefined)
      appendFileSync('feature.txt', `Revised for ${handed.map((comment) => comment.id).join(', ')}.\n`)
      commit(`revise ${slug}`)
      for (const comment of handed) {
        factory('comment', slug, comment.id, 'done', '--note', `answered ${comment.id}`)
      }
      factory('report', slug, 'done', '--complexity', 'low', '--complexity-reason', 'one file')
    },
  },
}
// Any phase: Claude's usage limit is reached at once.
for (const phaseBehaviours of Object.values(behaviours)) {
  phaseBehaviours['usage-limit'] = usageLimit
}
// Any phase: prints a Read and a Bash tool call, as a real agent's stream-json
// does, holds until the test releases it, then does the phase's work.
for (const [name, phaseBehaviours] of Object.entries(behaviours)) {
  phaseBehaviours['tools-and-hold'] = () => {
    printToolCalls([
      { name: 'Read', input: { file_path: 'src/todo.rs' } },
      { name: 'Bash', input: { command: 'cargo test' } },
    ])
    hold(phase)
    behaviours[name][DEFAULTS[name]]()
  }
}
const DEFAULTS = { planning: 'plan', building: 'build', verification: 'verify', publishing: 'publish', revise: 'revise' }

log(`started ${phase} ${slug}`)
let behaviour = next(phase)
// Holds the session until the test releases it, then takes the next line.
while (behaviour === 'hold') {
  hold(phase)
  behaviour = next(phase)
}
log(`${phase} ${slug}: ${behaviour}`)
if (behaviour !== 'nothing') {
  const act = behaviours[phase]?.[behaviour]
  if (!act) {
    log(`no behaviour ${behaviour} in ${phase}`)
    process.exit(2)
  }
  act()
  printResult()
}
log(`ended ${phase} ${slug}`)

/** The first behaviour scripted for the phase, taken off its list. */

// Prints what Claude Code 2.1.336 prints when the usage limit is reached, with
// a reset an hour ahead, and exits 1 as it does.
function usageLimit() {
  const resetsAt = Math.floor(Date.now() / 1000) + 3600
  const limit = { status: 'rejected', resetsAt, rateLimitType: 'five_hour', overageStatus: 'rejected', isUsingOverage: false }
  const line = "You've hit your 5-hour limit"
  const lines = [
    { type: 'rate_limit_event', rate_limit_info: limit, session_id: 'e2e' },
    {
      type: 'assistant',
      message: { model: '<synthetic>', role: 'assistant', type: 'message', content: [{ type: 'text', text: line }] },
      session_id: 'e2e',
      error: 'rate_limit',
      is_api_error_message: true,
      api_error_status: 429,
      api_error: 'usage_limit_reached',
      api_error_params: { rate_limit_info: limit, plan_limit_line: line },
    },
    {
      type: 'result',
      subtype: 'success',
      is_error: true,
      terminal_reason: 'api_error',
      api_error_status: 429,
      api_error_type: 'rate_limit_error',
      api_error: 'usage_limit_reached',
      result: line,
      session_id: 'e2e',
    },
  ]
  process.stdout.write(lines.map((entry) => `${JSON.stringify(entry)}\n`).join(''))
  log(`ended ${phase} ${slug}: usage limit`)
  process.exit(1)
}

// Prints the rate limit event Claude Code prints while its usage is allowed,
// with the five-hour window at \`utilization\`, resetting at \`resetsAt\` (seconds), and
// the weekly window at 45%, resetting three days later, as Claude Code prints both.
function printUsage(utilization, resetsAt) {
  const event = {
    type: 'rate_limit_event',
    rate_limit_info: {
      status: 'allowed',
      resetsAt,
      unifiedWindows: {
        five_hour: { utilization, resetsAt, status: 'allowed' },
        seven_day: { utilization: 0.45, resetsAt: resetsAt + 3 * 24 * 3600, status: 'allowed' },
      },
    },
    session_id: 'e2e',
    written_at: new Date().toISOString(),
  }
  process.stdout.write(`${JSON.stringify(event)}\n`)
}

// Prints the result line Claude Code ends a session with: what it cost.
function printResult() {
  const line = { type: 'result', subtype: 'success', total_cost_usd: 1.5, usage: { output_tokens: 1000, cache_creation_input_tokens: 2000 } }
  writeSync(1, `${JSON.stringify(line)}\n`)
}

// Prints one assistant message with a tool call for each of \`calls\`, as
// Claude Code's stream-json does.
function printToolCalls(calls) {
  calls.forEach((call, index) => {
    const line = {
      type: 'assistant',
      message: { role: 'assistant', content: [{ type: 'tool_use', id: `e2e-${index}`, ...call }] },
      session_id: 'e2e',
    }
    writeSync(1, `${JSON.stringify(line)}\n`)
  })
}

// Writes the plan, with the answers it was given and \`extra\` after them, and
// the other \`files\` of the plan by name, commits it and reports done.
function writePlan(extra, files = {}) {
  const answers = JSON.parse(factory('question', 'list', slug, '--json'))
  const lines = (Array.isArray(answers) ? answers : answers.questions ?? [])
    .filter((question) => question.status === 'answered')
    .map((question) => `- ${question.question} ${answerText(question)}`)
  const dir = join('plan', slug)
  mkdirSync(dir, { recursive: true })
  writeFileSync(
    join(dir, 'proposal.md'),
    `# Plan for ${slug}\n\n${task.description}\n\n## Decisions\n\n${lines.join('\n') || '- none asked'}\n` +
      (task.note ? `\n## Why it is planned again\n\n${task.note}\n` : '') +
      (task.comment ? `\n## What you said\n\n${task.comment}\n` : '') +
      (task.attachments?.length ? `\n## Images\n\n${task.attachments.map((attachment) => `- ${attachment.name}`).join('\n')}\n` : '') +
      extra,
  )
  for (const [name, content] of Object.entries(files)) {
    writeFileSync(join(dir, name), content)
  }
  commit(`plan ${slug}`)
  factory('report', slug, 'done')
}

function openPullRequest() {
  execFileSync('gh', ['pr', 'create', '--head', slug, '--title', task.description, '--body', 'Opened by the e2e agent'], {
    encoding: 'utf8',
  })
}

// Ticks the first \`count\` checkboxes of the task list at \`file\`.
function tick(file, count) {
  let left = count
  const lines = readFileSync(file, 'utf8')
    .split('\n')
    .map((line) => {
      if (left > 0 && /^- \[[ x]\] /.test(line)) {
        left -= 1
        return line.replace(/^- \[[ x]\]/, '- [x]')
      }
      return line
    })
  writeFileSync(file, lines.join('\n'))
}

function next(phase) {
  const file = join(STATE, 'agent', phase)
  const lines = existsSync(file) ? readFileSync(file, 'utf8').split('\n').filter(Boolean) : []
  if (lines.length === 0) {
    return DEFAULTS[phase]
  }
  writeFileSync(file, lines.slice(1).map((line) => `${line}\n`).join(''))
  return lines[0]
}

function hold(phase) {
  const release = join(STATE, `release-${phase}`)
  log(`${phase} ${slug}: holding`)
  const until = Date.now() + HOLD_MS
  while (!existsSync(release)) {
    if (Date.now() > until) {
      log(`${phase} ${slug}: never released`)
      process.exit(3)
    }
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 50)
  }
  // A release lets one held session go.
  unlinkSync(release)
}

function answerText(question) {
  const option = (question.options ?? []).find((candidate) => candidate.key === question.answer)
  return option ? option.text : question.answer
}

function factory(...args) {
  try {
    return execFileSync('factory', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] })
  } catch (error) {
    log(`factory ${args.join(' ')} failed: ${error.stderr ?? error.message}`)
    throw error
  }
}

function git(...args) {
  return execFileSync('git', args, { encoding: 'utf8' }).trim()
}

function commit(message) {
  git('add', '--all')
  git('commit', '--quiet', '--allow-empty', '--message', message)
}

function log(line) {
  appendFileSync(join(STATE, 'agent.log'), `${new Date().toISOString()} ${line}\n`)
}
