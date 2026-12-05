import { test, expect } from '../helpers/fixtures.js'

// The board's Queue button shows the scheduler's queue, across every
// project, and a row dragged onto another takes its place: the scheduler
// then takes the tasks in that order.

test('the user drags a task to the front of the queue and the scheduler takes it first', async ({ page, factory }) => {
  factory.cliIn(factory.paths.root, ['scheduler', 'pause'])
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('add', 'Export as JSON', '--slug', 'json-output')
  factory.cli('plan', 'add-due-dates')
  factory.cli('plan', 'json-output')
  await page.goto('/')

  await page.getByRole('banner').getByRole('button', { name: 'Queue · 2' }).click()
  const waiting = page.getByRole('dialog', { name: 'Queue' }).getByRole('list', { name: 'Waiting' })
  const rows = waiting.getByRole('listitem')
  await expect(rows).toHaveText([/^1todo-cli · Add due dates/, /^2todo-cli · Export as JSON/])

  await rows.nth(1).dragTo(rows.nth(0))

  await expect(rows).toHaveText([/^1todo-cli · Export as JSON/, /^2todo-cli · Add due dates/])
  expect(factory.cliIn(factory.paths.root, ['scheduler', 'status'])).toMatch(
    /waiting: {2}todo-cli\/json-output {2}paused\n.*waiting: {2}todo-cli\/add-due-dates {2}paused\n/s,
  )
})
