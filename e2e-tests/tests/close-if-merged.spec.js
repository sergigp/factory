import { rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { test, expect } from '../helpers/fixtures.js'

// A pull request the factory merged but could not clean up after (work in
// the worktree would be lost) leaves its task in merging, waiting on the
// user: "Close if merged" says why it cannot close yet, and closes it once
// the work is out of the way.

test('a merged task the factory could not clean up is closed from its screen', async ({ page, factory }) => {
  factory.holdCi()
  factory.scriptAgent({ publishing: ['publish'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await expect.poll(() => factory.status('add-due-dates').phase).toBe('ready-to-build')
  factory.cli('build', 'add-due-dates')
  await expect.poll(() => factory.status('add-due-dates').phase, { timeout: 30_000 }).toBe('review')

  // Someone is editing in the worktree when the pull request merges.
  const notes = join(factory.status('add-due-dates').worktree, 'notes.txt')
  writeFileSync(notes, 'not committed\n')
  factory.passCi('add-due-dates')
  await expect.poll(() => factory.status('add-due-dates').blocked, { timeout: 30_000 }).toMatch(/uncommitted file/)
  expect(factory.status('add-due-dates').phase).toBe('merging')
  expect(factory.pullRequest('add-due-dates')).toMatchObject({ state: 'MERGED' })
  // From now on only the user closes it.
  factory.setReviewPollSecs(3600)

  await page.goto('/')
  await page.getByRole('region', { name: 'Needs you' }).getByRole('button', { name: 'Add due dates' }).click()
  // The factory merged it: its pull request reads merged while the task waits.
  await expect(page.getByRole('region', { name: /^Pull request/ }).locator('.tag')).toHaveText('Merged')
  const card = page.getByRole('region', { name: 'Needs you' })
  const refused = page.waitForRequest((request) => request.method() === 'POST' && request.url().endsWith('/tasks/add-due-dates/close'))
  await card.getByRole('button', { name: 'Close if merged' }).click()
  await refused
  await expect(page.getByRole('alert').filter({ hasText: "The task's worktree has uncommitted work that would be lost." })).toBeVisible()
  expect(factory.status('add-due-dates').phase).toBe('merging')

  rmSync(notes)
  const closed = page.waitForRequest((request) => request.method() === 'POST' && request.url().endsWith('/tasks/add-due-dates/close'))
  await card.getByRole('button', { name: 'Close if merged' }).click()
  await closed
  await expect(page.getByRole('status').filter({ hasText: 'Pull request merged. Task closed.' })).toBeVisible()
  expect(factory.status('add-due-dates')).toMatchObject({ phase: 'closed', worktree: null })
})
