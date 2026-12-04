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
import { appendFileSync, existsSync, mkdirSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const STATE = process.env.E2E_STATE
if (!STATE) {
  console.error('E2E_STATE is not set')
  process.exit(2)
}
const HOLD_MS = 60_000

// The title agent: started as `--print <prompt> --output-format text`, in no
// worktree. It answers what `$E2E_STATE/title` holds (see `scriptTitle` in
// helpers/factory.js), and fails when nothing is scripted.
if (process.argv[4] === '--output-format' && process.argv[5] === 'text') {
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
    // Fixes what a human decided to fix, then reports done; a finding the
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
      factory('report', slug, 'done')
    },
  },
  publishing: {
    publish() {
      execFileSync('gh', ['pr', 'create', '--head', slug, '--title', task.description, '--body', 'Opened by the e2e agent'], {
        encoding: 'utf8',
      })
      factory('report', slug, 'done')
    },
  },
}
const DEFAULTS = { planning: 'plan', building: 'build', verification: 'verify', publishing: 'publish' }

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
}
log(`ended ${phase} ${slug}`)

/** The first behaviour scripted for the phase, taken off its list. */

// Writes the plan, with the answers it was given and \`extra\` after them, commits it and reports done.
function writePlan(extra) {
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
      extra,
  )
  commit(`plan ${slug}`)
  factory('report', slug, 'done')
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
