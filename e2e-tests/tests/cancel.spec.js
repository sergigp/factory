import { test, expect } from '../helpers/fixtures.js'

// A task can be cancelled at any moment, also while its agent is at work:
// the agent is stopped first, and the task ends up in Closed.

test('a task whose agent is at work is cancelled from its screen and shows in Closed', async ({ page, factory }) => {
  factory.scriptAgent({ planning: ['hold'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await page.goto('/')

  const planning = page.getByRole('region', { name: 'Planning' })
  await expect(planning.getByText('Agent is planning')).toBeVisible()
  await planning.getByRole('button', { name: 'Add due dates' }).click()
  await page.getByRole('button', { name: 'Cancel task' }).click()
  const dialog = page.getByRole('dialog', { name: 'Cancel this task?' })
  await expect(dialog.getByRole('listitem').first()).toHaveText('The agent at work on it is stopped.')
  await dialog.getByRole('button', { name: 'Cancel task' }).click()

  await expect(dialog).toBeHidden()
  await expect(page.getByRole('status').filter({ hasText: 'Cancelled. The branch add-due-dates is kept.' })).toBeVisible()
  const today = new Date().toLocaleDateString('en-GB', { day: 'numeric', month: 'short' })
  const card = page.getByRole('region', { name: 'Closed' }).getByRole('article')
  await expect(card.getByRole('button', { name: 'Add due dates' })).toBeVisible()
  const head = card.getByRole('button', { name: 'Add due dates' }).locator('..')
  await expect(head.getByText('Cancelled', { exact: true })).toBeVisible()
  await expect(card.getByText(`Cancelled ${today}`, { exact: true })).toBeVisible()
  await expect(page.getByRole('button', { name: /cancelled/ })).toHaveCount(0)
  expect(factory.status('add-due-dates')).toMatchObject({ phase: 'cancelled', agent_running: false })
})
