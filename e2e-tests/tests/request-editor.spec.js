import { writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { test, expect } from '../helpers/fixtures.js'

// A backlog task's request is written on its page: it saves by itself, and
// its images can be taken off before planning starts.

/** A PNG of one pixel. */
const PIXEL = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==',
  'base64',
)

test('a backlog request is edited in place and its images removed', async ({ page, factory }) => {
  const image = join(factory.paths.root, 'sketch.png')
  writeFileSync(image, PIXEL)
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates', '--image', image)
  await page.goto('/')
  await page.getByRole('region', { name: 'Not started' }).getByRole('button', { name: 'Add due dates' }).click()

  const request = page.getByRole('article', { name: 'Your request' })
  await request.getByRole('button', { name: 'Edit' }).click()
  await request.getByRole('textbox', { name: 'Markdown' }).fill('Add due dates, and list the overdue ones')
  await expect(request.getByRole('region', { name: 'Preview' })).toHaveText('Add due dates, and list the overdue ones')
  await expect(request.getByRole('status')).toHaveText('● Saved')
  expect(factory.status('add-due-dates').description).toBe('Add due dates, and list the overdue ones')

  await request.getByRole('button', { name: 'Remove 01-sketch.png' }).click()
  await expect(request.getByRole('button', { name: 'Open 01-sketch.png' })).toHaveCount(0)
  expect(factory.status('add-due-dates').attachments).toEqual([])

  await page.getByRole('button', { name: 'Start planning' }).click()
  await expect.poll(() => factory.status('add-due-dates').phase).not.toBe('backlog')
})
