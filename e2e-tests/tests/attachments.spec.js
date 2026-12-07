import { existsSync } from 'node:fs'
import { test, expect } from '../helpers/fixtures.js'

/** A PNG of one pixel. */
const PIXEL = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==',
  'base64',
)

function png(name) {
  return { name, mimeType: 'image/png', buffer: PIXEL }
}

// Images a human gives a task on the board, when adding it, with an answer
// and with feedback on its plan: the planning agent reads them from
// `factory status` (the fake one lists them in its plan), and the task's
// page shows them.
test('images added with a task, an answer and feedback reach its agent and its page', async ({ page, factory }) => {
  factory.scriptAgent({ planning: ['ask'] })
  await page.goto('/')

  await page.getByRole('button', { name: 'Add the first task' }).click()
  const dialog = page.getByRole('dialog', { name: 'New task' })
  await dialog.getByLabel('What do you want?').fill('Add due dates to tasks')
  await dialog.getByLabel('Add images').setInputFiles(png('screenshot.png'))
  await expect(dialog.getByRole('img', { name: 'screenshot.png' })).toBeVisible()
  await expect(dialog.getByLabel('What do you want?')).toHaveValue('Add due dates to tasks\n![screenshot](screenshot.png)\n')
  await dialog.getByRole('button', { name: 'Add and start planning' }).click()
  await expect(dialog).toBeHidden()
  // Named from its words; its description points at the stored image.
  expect(factory.status('add-due-dates-tasks').description).toBe('Add due dates to tasks\n![screenshot](01-screenshot.png)')

  // The planner asks; the answer goes with an image.
  const waiting = page.getByRole('region', { name: 'Needs you' })
  await waiting.getByRole('button', { name: 'Answer 1 question' }).click()
  await page.getByRole('button', { name: 'Add a note or image' }).click()
  await page.getByLabel('Add images').setInputFiles(png('mockup.png'))
  await page.getByRole('button', { name: 'Send answer, resume planning' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Answers sent. An agent resumed planning.' })).toBeVisible()

  // The plan lists both images.
  await waiting.getByRole('button', { name: 'Review plan' }).click()
  const plan = page.getByRole('article', { name: 'Proposal' })
  await expect(plan.getByRole('heading', { name: 'Images' })).toBeVisible()
  await expect(plan.getByText('01-screenshot.png')).toBeVisible()
  await expect(plan.getByText('02-mockup.png')).toBeVisible()

  // Feedback goes with a third image; the next plan lists it too.
  await page.getByLabel('Or send it back').fill('Use these colours')
  await page.getByLabel('Add images').setInputFiles(png('colours.png'))
  await page.getByRole('button', { name: 'Send feedback, plan again' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Feedback sent. The task is back in Planning.' })).toBeVisible()
  await waiting.getByRole('button', { name: 'Review plan' }).click()
  await expect(plan.getByText('03-colours.png')).toBeVisible()

  // The request shows them, and each opens at full size.
  await page.getByRole('navigation', { name: 'Documents' }).getByRole('button', { name: 'Your request 3 images' }).click()
  const images = page.getByRole('article', { name: 'Your request' }).getByRole('list', { name: 'Images', exact: true })
  for (const name of ['01-screenshot.png', '02-mockup.png', '03-colours.png']) {
    await expect(images.getByRole('button', { name: `Open ${name}` })).toBeVisible()
  }
  await images.getByRole('button', { name: 'Open 01-screenshot.png' }).click()
  await expect(page.getByRole('dialog', { name: '01-screenshot.png' }).getByRole('img', { name: '01-screenshot.png' })).toBeVisible()

  const attachments = factory.status('add-due-dates-tasks').attachments
  expect(attachments.map((attachment) => [attachment.name, attachment.media_type, existsSync(attachment.path)])).toEqual([
    ['01-screenshot.png', 'image/png', true],
    ['02-mockup.png', 'image/png', true],
    ['03-colours.png', 'image/png', true],
  ])
})
