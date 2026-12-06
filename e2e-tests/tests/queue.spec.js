import { test, expect } from '../helpers/fixtures.js'

// The board's Queue section shows this project's queued tasks, numbered by
// their place in the scheduler's queue, and a row dragged onto another takes
// its place: the scheduler then takes the tasks in that order. "Whole queue"
// opens the queue of every project.

test('the user drags a task to the front of the queue and the scheduler takes it first', async ({ page, factory }) => {
  factory.cliIn(factory.paths.root, ['scheduler', 'pause'])
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('add', 'Export as JSON', '--slug', 'json-output')
  factory.cli('plan', 'add-due-dates')
  factory.cli('plan', 'json-output')
  await page.goto('/')

  const queue = page.getByRole('region', { name: 'Queue' })
  const rows = queue.getByRole('list', { name: 'Queued tasks' }).getByRole('listitem')
  await expect(rows).toHaveText([/1.*Add due dates/, /2.*Export as JSON/])

  await rows.nth(1).dragTo(rows.nth(0))

  await expect(rows).toHaveText([/1.*Export as JSON/, /2.*Add due dates/])
  await queue.getByRole('button', { name: 'Whole queue' }).click()
  const waiting = page.getByRole('dialog', { name: 'Queue' }).getByRole('list', { name: 'Waiting' })
  await expect(waiting.getByRole('listitem')).toHaveText([/^1todo-cli · Export as JSON/, /^2todo-cli · Add due dates/])
  expect(factory.cliIn(factory.paths.root, ['scheduler', 'status'])).toMatch(
    /waiting: {2}todo-cli\/json-output {2}paused\n.*waiting: {2}todo-cli\/add-due-dates {2}paused\n/s,
  )
})
