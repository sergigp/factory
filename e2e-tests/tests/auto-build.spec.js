import { test, expect } from '../helpers/fixtures.js'

// The plan of an auto-build task goes to building with nobody approving it.
test('a task added with auto build is planned and built without approval', async ({ page, factory }) => {
  factory.scriptAgent({ planning: ['plan'] })
  await page.goto('/')

  await page.getByRole('button', { name: 'Add the first task' }).click()
  const dialog = page.getByRole('dialog', { name: 'New task' })
  await dialog.getByLabel('What do you want?').fill('Add due dates to tasks')
  await dialog.getByRole('checkbox', { name: 'Auto build' }).check()
  await dialog.getByRole('button', { name: 'Add and start planning' }).click()
  await expect(dialog).toBeHidden()

  const closed = page.getByRole('region', { name: 'Done recently' })
  await expect(closed.getByRole('button', { name: 'Add due dates to tasks' })).toBeVisible()
  await expect(page.getByRole('region', { name: 'Needs you' })).toBeHidden()

  expect(factory.status('add-due-dates-tasks')).toMatchObject({ phase: 'closed', auto_build: true })
  const history = JSON.stringify(JSON.parse(factory.cli('history', 'add-due-dates-tasks', '--json')))
  expect(history).toContain('"event":"auto build","from":"planning","to":"building"')
  expect(history).not.toContain('"event":"approved"')
  expect(history).not.toContain('ready-to-build')
})
