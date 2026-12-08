import { test, expect } from '../helpers/fixtures.js'

// A task not started yet is deleted from its screen: it is gone from the
// board and the factory.

test('a task in the backlog is deleted from its screen', async ({ page, factory }) => {
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  await page.goto('/')
  await page.getByRole('region', { name: 'Not started' }).getByRole('button', { name: /Add due dates/ }).click()

  const deleted = page.waitForRequest((request) => request.method() === 'DELETE' && request.url().endsWith('/tasks/add-due-dates'))
  await page.getByRole('button', { name: 'Delete task' }).click()
  await deleted

  await expect(page.getByRole('heading', { name: 'No tasks in todo-cli yet' })).toBeVisible()
  expect(() => factory.status('add-due-dates')).toThrow(/add-due-dates/)
})
