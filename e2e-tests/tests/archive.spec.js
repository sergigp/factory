import { test, expect } from '../helpers/fixtures.js'

// A task closed or cancelled before today leaves the board for the Archive,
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
  const row = page.getByRole('listitem').filter({ hasText: 'Sync todos with a remote server' })
  await expect(row.getByText('cancelled', { exact: true })).toBeVisible()
  expect(factory.status('remote-sync')).toMatchObject({ phase: 'cancelled', archived: true })

  await row.getByRole('button', { name: /Sync todos with a remote server/ }).click()
  await expect(page.getByRole('heading', { name: 'Activity' })).toBeVisible()
  await expect(page.getByRole('button', { name: 'Remove record' })).toHaveCount(0)
  await expect(page.getByRole('button', { name: 'Cancel task' })).toHaveCount(0)

  await page.getByRole('button', { name: 'Copy into a new task' }).click()
  const dialog = page.getByRole('dialog', { name: 'New task' })
  await expect(dialog.getByRole('textbox', { name: 'What do you want?' })).toHaveValue('Sync todos with a remote server')
  await dialog.getByRole('textbox', { name: /Short name/ }).fill('remote-sync-again')
  await dialog.getByRole('button', { name: 'Add to backlog' }).click()

  await expect(dialog).toBeHidden()
  await page.getByRole('button', { name: 'Archive' }).click()
  await page.getByRole('button', { name: 'Board' }).click()
  const notStarted = page.getByRole('region', { name: 'Not started' })
  await expect(notStarted.getByRole('button', { name: /Sync todos with a remote server/ })).toBeVisible()
})
