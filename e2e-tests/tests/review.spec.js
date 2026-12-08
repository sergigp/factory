import { test, expect } from '../helpers/fixtures.js'

// The factory watches a task's pull request in review: a comment sends it to
// a revise agent, a pull request that needs a person waits for their
// approval, and either merges once ready.

/** A task approved and on its way to a pull request, published as `publishing`. */
async function publishedTask(factory, publishing) {
  factory.scriptAgent({ publishing: [publishing] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await expect.poll(() => factory.status('add-due-dates').phase).toBe('ready-to-build')
}

test('a review comment sends the pull request to revise and it merges after', async ({ page, factory }) => {
  // The pull request stays in review until its CI ends: there is time to comment.
  factory.holdCi()
  await publishedTask(factory, 'publish')
  factory.cli('build', 'add-due-dates')
  await page.goto('/')
  const pullRequests = page.getByRole('region', { name: 'Pull requests' })
  await expect(pullRequests.getByText('watching for CI and review comments')).toBeVisible({ timeout: 30_000 })

  const id = factory.comment('add-due-dates', { author: 'alice', body: 'Call it due_at.', path: 'feature.txt', line: 1 })
  factory.passCi('add-due-dates')

  // The revise agent answers the comment, and the pull request merges alone.
  const closed = page.getByRole('region', { name: 'Done recently' })
  await expect(closed.getByRole('button', { name: 'Add due dates' })).toBeVisible({ timeout: 30_000 })
  expect(factory.pullRequest('add-due-dates')).toMatchObject({ state: 'MERGED' })
  await closed.getByRole('button', { name: 'Add due dates' }).click()
  await page.getByRole('navigation', { name: 'Documents' }).getByRole('button', { name: /^Pull request/ }).click()
  const comments = page.getByRole('heading', { name: 'Comments on the pull request · 1' }).locator('..')
  await expect(comments.getByText('alice')).toBeVisible()
  await expect(comments.getByText(`Done: answered ${id}`)).toBeVisible()
  await page.getByRole('button', { name: 'All activity ▸' }).click()
  const history = page.getByRole('article', { name: 'Activity' })
  await expect(history.getByText('Sent to revise: comments.')).toBeVisible()
  await expect(history.getByText(`Comment ${id}: done: answered ${id}.`)).toBeVisible()
  await expect(history.getByText('Merged: squash.')).toBeVisible()
})

test('a pull request that needs a person merges once approved from the task screen', async ({ page, factory }) => {
  await publishedTask(factory, 'publish-medium')
  factory.cli('build', 'add-due-dates')
  await page.goto('/')

  // Medium is above the project's limit: the route needs a person.
  const waiting = page.getByRole('region', { name: 'Needs you' })
  await expect(waiting.getByText(/^Pull request #\d+ waits for your approval/)).toBeVisible({ timeout: 30_000 })
  await expect(waiting.getByRole('button', { name: 'Approve and merge' })).toBeVisible()
  await waiting.getByRole('button', { name: 'Add due dates' }).click()

  await page.getByRole('navigation', { name: 'Documents' }).getByRole('button', { name: /^Route/ }).click()
  const route = page.getByRole('region', { name: 'Route' })
  await expect(route.getByText('Needs a person', { exact: true })).toBeVisible()
  await expect(route.getByText('Complexity: medium')).toBeVisible()
  const approved = page.waitForRequest((request) => request.method() === 'POST' && request.url().endsWith('/approve'))
  await page.getByRole('button', { name: 'Approve', exact: true }).click()
  await approved

  // The next watch sees the approval and merges.
  await expect.poll(() => factory.status('add-due-dates').phase, { timeout: 30_000 }).toBe('closed')
  expect(factory.ghCalls()).toContainEqual(['pr', 'comment', factory.pullRequest('add-due-dates').url, '--body', '/approve'])
  expect(factory.pullRequest('add-due-dates')).toMatchObject({ state: 'MERGED', labels: ['route:human'] })
})
