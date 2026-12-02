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

  const waiting = page.getByRole('region', { name: 'Waiting on you' })
  await expect(waiting.getByText('Failed check: plan written.')).toBeVisible()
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
  await expect(page.getByRole('tabpanel').getByText('Write the plan file this time.')).toBeVisible()
})

test("the factory's refusal to start an agent it cannot find is shown in its own words", async ({ page, factory }) => {
  const missing = join(factory.paths.root, 'no-such-agent')
  factory.useAgentCommand(missing)
  factory.slowLoginCheck(2000)
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  await page.goto('/')
  await page.getByRole('region', { name: 'Backlog' }).getByRole('button', { name: 'Start planning' }).click()

  // While the scheduler's run holds the task, checking what its agent
  // needs, the board reads it (another client's change makes it): an agent
  // seems to run it. Once the run gives up, the board must hear that none
  // does.
  await expect.poll(() => factory.loginChecks()).toBe(1)
  factory.cli('add', 'Add reminders', '--slug', 'add-reminders')
  const planning = page.getByRole('region', { name: 'Planning' })
  await expect(planning.getByText('Agent is planning')).toBeVisible()
  const waiting = page.getByRole('region', { name: 'Waiting on you' })
  await expect(waiting.getByText('It is ready for planning, and no agent is running.')).toBeVisible()

  factory.slowLoginCheck(0)
  await waiting.getByRole('button', { name: 'Start agent' }).click()
  const refusal = page.getByRole('alert')
  await expect(refusal.getByText('The factory refused')).toBeVisible()
  await expect(refusal.getByText(`the agent's command \`${missing}\` was not found`, { exact: false })).toBeVisible()

  // Once the config names an agent that is there, starting it works.
  factory.useAgentCommand(null)
  await waiting.getByRole('button', { name: 'Start agent' }).click()
  await expect(refusal).toBeHidden()
  await expect(waiting.getByRole('button', { name: 'Review plan' })).toBeVisible()
})

test('a task whose worktree has uncommitted work is only cancelled once the user discards it', async ({ page, factory }) => {
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await page.goto('/')
  const waiting = page.getByRole('region', { name: 'Waiting on you' })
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
  await expect(page.getByRole('button', { name: '1 cancelled' })).toBeVisible()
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
  await expect(page.getByRole('region', { name: 'Backlog' }).getByRole('button', { name: 'Add due dates, again' })).toBeVisible()
})
