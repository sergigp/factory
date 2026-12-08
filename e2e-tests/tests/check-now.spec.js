import { test, expect } from '../helpers/fixtures.js'

// "Check now" on a task in review watches its pull request at once, without
// waiting for the factory's next watch: a pull request that became ready
// since merges there and then.

test('a pull request whose CI passed merges once the user checks it now', async ({ page, factory }) => {
  // The pull request is watched only when the user asks, and its CI runs.
  factory.setReviewPollSecs(3600)
  factory.holdCi()
  factory.scriptAgent({ publishing: ['publish'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await expect.poll(() => factory.status('add-due-dates').phase).toBe('ready-to-build')
  factory.cli('build', 'add-due-dates')
  await page.goto('/')
  const pullRequests = page.getByRole('region', { name: 'Pull requests' })
  await expect(pullRequests.getByText('watching for CI and review comments')).toBeVisible({ timeout: 30_000 })
  await pullRequests.getByRole('button', { name: 'Add due dates' }).click()
  const standing = page.getByRole('region', { name: 'Where it stands' })
  await expect(standing.getByRole('heading', { name: 'In review' })).toBeVisible()

  factory.passCi('add-due-dates')
  const checked = page.waitForRequest((request) => request.method() === 'POST' && request.url().endsWith('/tasks/add-due-dates/run'))
  await standing.getByRole('button', { name: 'Check now' }).click()
  await checked

  await expect(page.getByRole('region', { name: 'Outcome' }).getByText('✓ Merged')).toBeVisible()
  expect(factory.status('add-due-dates').phase).toBe('closed')
  expect(factory.pullRequest('add-due-dates')).toMatchObject({ state: 'MERGED' })
})
