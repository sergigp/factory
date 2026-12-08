import { test, expect } from '../helpers/fixtures.js'

// A task closed or cancelled before the last 3 days leaves the board for the Archive,
// where it opens read-only and a cancelled one can be copied.

test('an archived task leaves the board and opens read-only from the archive', async ({ page, factory }) => {
  factory.cli('add', 'Sync todos with a remote server', '--slug', 'remote-sync')
  factory.cli('cancel', 'remote-sync')
  factory.backdate('remote-sync', 8)

  await page.goto('/')
  await expect(page.getByRole('button', { name: 'New task' })).toBeVisible()
  await expect(page.getByRole('button', { name: /Sync todos with a remote server/ })).toHaveCount(0)

  await page.getByRole('button', { name: 'Archive' }).click()
  await expect(page.getByRole('heading', { name: 'Archive' })).toBeVisible()
  const screens = page.getByRole('navigation', { name: 'Screens' })
  await expect(screens.getByRole('button', { name: 'Archive' })).toHaveAttribute('aria-current', 'page')
  const row = page.getByRole('region', { name: 'Archived tasks' }).getByRole('listitem').filter({ hasText: 'Sync todos with a remote server' })
  await expect(row.getByText(/^✕ Cancelled on /)).toBeVisible()
  expect(factory.status('remote-sync')).toMatchObject({ phase: 'cancelled', archived: true })

  await row.getByRole('button', { name: /Sync todos with a remote server/ }).click()
  await expect(page.getByRole('heading', { name: 'Activity' })).toBeVisible()
  await expect(page.getByRole('button', { name: 'Remove record' })).toHaveCount(0)
  await expect(page.getByRole('button', { name: 'Cancel task' })).toHaveCount(0)

  await page.getByRole('button', { name: 'Copy into a new task' }).click()
  const dialog = page.getByRole('dialog', { name: 'New task' })
  await expect(dialog.getByRole('textbox', { name: 'What do you want?' })).toHaveValue('Sync todos with a remote server')
  await dialog.getByRole('button', { name: 'Add to backlog' }).click()

  await expect(dialog).toBeHidden()
  expect(factory.status('sync-todos-remote-server')).toMatchObject({ phase: 'backlog' })
  await page.getByRole('button', { name: 'Archive' }).click()
  await screens.getByRole('button', { name: 'Board' }).click()
  const notStarted = page.getByRole('region', { name: 'Not started' })
  await expect(notStarted.getByRole('button', { name: /Sync todos with a remote server/ })).toBeVisible()
})

test('an archived task shows what its agents spent and took', async ({ page, factory }) => {
  factory.scriptAgent({ planning: ['tools-and-hold'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await page.goto('/')
  await expect(page.getByRole('list', { name: 'Live tail' })).toBeVisible()
  // Agent time is counted in whole seconds: the session must last one.
  await page.waitForTimeout(1100)
  factory.release('planning')
  await expect.poll(() => factory.status('add-due-dates').phase).toBe('ready-to-build')
  factory.cli('cancel', 'add-due-dates')
  factory.backdate('add-due-dates', 4)

  await page.reload()
  await page.getByRole('button', { name: 'Archive' }).click()

  const list = page.getByRole('region', { name: 'Archived tasks' })
  const row = list.getByRole('listitem').filter({ hasText: 'Add due dates' })
  await expect(row.getByTitle('Cost')).toHaveText('$1.50')
  await expect(row.getByTitle('Agent time')).toHaveText('<1 m')
  await expect(list.getByRole('heading')).toHaveText(/· 1 task · \$2$/)
  const aside = page.getByRole('complementary', { name: 'Archive summary' })
  await expect(aside.getByRole('listitem').filter({ hasText: 'spent' })).toHaveText('$2 spent')
  await expect(aside.getByRole('list', { name: 'Cost by phase' }).getByRole('listitem')).toHaveText(['Planning 100%'])

  await page.getByRole('combobox', { name: 'Sort' }).selectOption({ label: 'Most expensive' })

  await expect(list.getByRole('heading')).toHaveCount(0)
  await expect(list.getByRole('listitem').first()).toContainText('Add due dates')
})
