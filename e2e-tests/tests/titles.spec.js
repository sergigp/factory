import { test, expect } from '../helpers/fixtures.js'

// The server's title agent names each task added, and the board shows the
// task by that name as soon as it is made.

const DESCRIPTION =
  'Let a todo have a due date, set with --due when it is added. ' +
  'The list command shows the due date next to each todo. ' +
  'A new --overdue flag lists only the todos whose due date has passed.'

test('the board shows a task by the title the agent made', async ({ page, factory }) => {
  factory.scriptTitle('Due dates and overdue filter')
  factory.holdTitle()
  await page.goto('/')
  await expect(page.getByRole('heading', { name: 'No tasks in todo-cli yet' })).toBeVisible()

  await page.getByRole('button', { name: 'Add the first task' }).click()
  const dialog = page.getByRole('dialog', { name: 'New task' })
  await dialog.getByLabel('What do you want?').fill(DESCRIPTION)
  await dialog.getByLabel('Short name (optional)').fill('add-due-dates')
  await dialog.getByRole('button', { name: 'Add to backlog' }).click()

  // While the agent makes the title, the card says so, not the description.
  const backlog = page.getByRole('region', { name: 'Not started' })
  await expect(backlog.getByText('Naming the task…')).toBeVisible()
  await expect(backlog.getByText(/Let a todo have a due date/)).toHaveCount(0)

  factory.releaseTitle()
  await expect(backlog.getByRole('button', { name: '#1 Due dates and overdue filter' })).toBeVisible()
  await expect(backlog.getByText('Naming the task…')).toHaveCount(0)

  await backlog.getByRole('button', { name: '#1 Due dates and overdue filter' }).click()
  await expect(page.getByRole('heading', { name: 'Activity' })).toBeVisible()
  await expect(page.getByText(DESCRIPTION, { exact: true }).and(page.locator('p'))).toBeVisible()
})

test('editing a backlog task gives it a new title', async ({ page, factory }) => {
  const edited = `${DESCRIPTION} Todos can be sorted by due date.`
  factory.scriptTitle('Due dates')
  await page.goto('/')
  await page.getByRole('button', { name: 'Add the first task' }).click()
  const dialog = page.getByRole('dialog', { name: 'New task' })
  await dialog.getByLabel('What do you want?').fill(DESCRIPTION)
  await dialog.getByLabel('Short name (optional)').fill('add-due-dates')
  await dialog.getByRole('button', { name: 'Add to backlog' }).click()
  const backlog = page.getByRole('region', { name: 'Not started' })
  await expect(backlog.getByRole('button', { name: '#1 Due dates', exact: true })).toBeVisible()

  factory.scriptTitle('Due dates and overdue filter')
  await backlog.getByRole('button', { name: '#1 Due dates', exact: true }).click()
  await page.getByRole('button', { name: 'Edit description' }).click()
  await page.getByLabel('Description').fill(edited)
  await page.getByRole('button', { name: 'Save description' }).click()

  await expect(page.getByText(edited, { exact: true }).and(page.locator('p'))).toBeVisible()
  await expect(page.getByRole('list', { name: 'Latest activity' }).getByText('You edited the description.')).toBeVisible()
  await page.getByRole('button', { name: 'Board' }).click()
  await expect(backlog.getByRole('button', { name: '#1 Due dates and overdue filter' })).toBeVisible()
})
