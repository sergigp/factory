import { test, expect } from '../helpers/fixtures.js'

// A task can be cancelled at any moment, also while its agent is at work:
// the agent is stopped first, and the task ends up in Done recently.

test('a task whose agent is at work is cancelled from its screen and shows in Closed', async ({ page, factory }) => {
  factory.scriptAgent({ planning: ['hold'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await page.goto('/')

  const running = page.getByRole('region', { name: 'Running' })
  await expect(running.getByText('agent running')).toBeVisible()
  await running.getByRole('button', { name: 'Add due dates' }).click()
  await page.getByRole('button', { name: 'Cancel task' }).click()
  const dialog = page.getByRole('dialog', { name: 'Cancel this task?' })
  await expect(dialog.getByRole('listitem').first()).toHaveText('The agent at work on it is stopped.')
  await dialog.getByRole('button', { name: 'Cancel task' }).click()

  await expect(dialog).toBeHidden()
  await expect(page.getByRole('status').filter({ hasText: 'Cancelled. The branch add-due-dates is kept.' })).toBeVisible()
  const done = page.getByRole('region', { name: 'Done recently' }).getByRole('listitem')
  await expect(done.getByRole('button', { name: 'Add due dates' })).toBeVisible()
  await expect(done.getByText('Cancelled', { exact: true })).toBeVisible()
  await expect(done.getByText(/^✕ Cancelled at \d\d:\d\d$/)).toBeVisible()
  await expect(page.getByRole('region', { name: 'Running' })).toHaveCount(0)
  expect(factory.status('add-due-dates')).toMatchObject({ phase: 'cancelled', agent_running: false })

  await done.getByRole('button', { name: 'Add due dates' }).click()
  const outcome = page.getByRole('region', { name: 'Outcome' })
  await expect(outcome.getByText('✕ Cancelled')).toBeVisible()
  await expect(outcome.getByText(/branch kept$/)).toBeVisible()
})
