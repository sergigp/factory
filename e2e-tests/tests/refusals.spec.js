import { writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { test, expect } from '../helpers/fixtures.js'

// What the factory refuses, or stops on, reaches the user on the board in
// words they can act on, and acting on it gets the task going again.

test('a gate that keeps failing stops the task, and the board shows what failed', async ({ page, factory }) => {
  // The planner says it is done without writing the plan, every round.
  factory.scriptAgent({ planning: ['skip-plan', 'skip-plan', 'skip-plan'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await page.goto('/')

  const waiting = page.getByRole('region', { name: 'Needs you' })
  await expect(waiting.getByText(/^Agent stuck: \d+ failed rounds \(plan written\) · gave up /)).toBeVisible()
  await expect(waiting.getByRole('button', { name: 'Retry' })).toBeVisible()
  await waiting.getByRole('button', { name: 'See what failed' }).click()
  await expect(page.getByRole('heading', { name: /^Planning stopped: / })).toBeVisible()
  await expect(page.getByText(/The last attempt failed: plan written/)).toBeVisible()

  await page.getByRole('button', { name: 'Run the checks now' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Run just now in the worktree' })).toBeVisible()
  await expect(page.getByRole('row', { name: 'plan written Fail' })).toBeVisible()
  await expect(page.getByRole('row', { name: 'questions answered Pass' })).toBeVisible()
  await expect(page.getByLabel('Output of plan written')).toContainText('test -f plan/add-due-dates/proposal.md')

  // The user tells the agent what to do; a fresh one plans with it.
  await page.getByLabel('Comment for the agent (optional)').fill('Write the plan file this time.')
  await page.getByRole('button', { name: 'Answer and resume planning' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Answer sent. An agent resumed planning.' })).toBeVisible()
  await waiting.getByRole('button', { name: 'Review plan' }).click()
  await expect(page.getByRole('tabpanel', { name: 'Plan' }).getByText('Write the plan file this time.')).toBeVisible()
})

test('a project that is not set up says what it misses, starts nothing, and starts once it is set up', async ({ page, factory }) => {
  const missing = join(factory.paths.root, 'no-such-agent')
  factory.useAgentCommand(missing)
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  await page.goto('/')

  // The board says what the project misses, and planning cannot start.
  const notReady = page.getByRole('alert').filter({ hasText: 'This project is not ready' })
  await expect(notReady).toContainText(`the agent's command \`${missing}\` was not found`)
  const notStarted = page.getByRole('region', { name: 'Not started' })
  await expect(notStarted.getByRole('button', { name: 'Plan', exact: true })).toBeDisabled()

  // Another client is refused too, and the task stays where it was.
  expect(() => factory.cli('plan', 'add-due-dates')).toThrow(/project 'todo-cli' is not ready/)
  expect(factory.status('add-due-dates')).toMatchObject({ phase: 'backlog', worktree: null })

  // Once the config names an agent that is there, planning starts.
  factory.useAgentCommand(null)
  await expect(notReady).toBeHidden()
  await notStarted.getByRole('button', { name: 'Plan', exact: true }).click()
  const waiting = page.getByRole('region', { name: 'Needs you' })
  await expect(waiting.getByRole('button', { name: 'Review plan' })).toBeVisible()
})

test('a task whose worktree has uncommitted work is only cancelled once the user discards it', async ({ page, factory }) => {
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await page.goto('/')
  const waiting = page.getByRole('region', { name: 'Needs you' })
  await expect(waiting.getByRole('button', { name: 'Review plan' })).toBeVisible()

  // Someone is editing in the worktree.
  writeFileSync(join(factory.status('add-due-dates').worktree, 'notes.txt'), 'not committed\n')

  await waiting.getByRole('button', { name: 'Add due dates' }).click()
  await page.getByRole('button', { name: 'Cancel task' }).click()
  const dialog = page.getByRole('dialog', { name: 'Cancel this task?' })
  await dialog.getByRole('button', { name: 'Cancel task' }).click()
  await expect(dialog.getByRole('alert')).toContainText('The worktree has uncommitted work. Cancelling deletes it.')
  await expect(dialog.getByRole('button', { name: 'Cancel task' })).toBeDisabled()
  expect(factory.status('add-due-dates').phase).toBe('ready-to-build')

  await dialog.getByLabel('Discard the uncommitted work').check()
  await dialog.getByRole('button', { name: 'Cancel task' }).click()
  await expect(dialog).toBeHidden()
  await expect(page.getByRole('status').filter({ hasText: 'Cancelled. The branch add-due-dates is kept.' })).toBeVisible()
  await expect(page.getByRole('region', { name: 'Done today' }).getByRole('button', { name: 'Add due dates' })).toBeVisible()
  expect(factory.status('add-due-dates')).toMatchObject({ phase: 'cancelled', worktree: null })
})

test('a short name that is taken is refused in the new task dialog', async ({ page, factory }) => {
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  await page.goto('/')

  await page.getByRole('button', { name: 'New task' }).click()
  const dialog = page.getByRole('dialog', { name: 'New task' })
  await dialog.getByLabel('What do you want?').fill('Add due dates, again')
  await dialog.getByLabel('Short name (optional)').fill('add-due-dates')
  await dialog.getByRole('button', { name: 'Add to backlog' }).click()
  await expect(dialog.getByRole('alert')).toContainText('A task with that short name already exists. Pick another name.')

  await dialog.getByLabel('Short name (optional)').fill('add-due-dates-again')
  await dialog.getByRole('button', { name: 'Add to backlog' }).click()
  await expect(dialog).toBeHidden()
  await expect(page.getByRole('region', { name: 'Not started' }).getByRole('button', { name: 'Add due dates, again' })).toBeVisible()
})
