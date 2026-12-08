import { test, expect } from '../helpers/fixtures.js'

// The route of a task's pull request, set by the factory from its
// complexity, is switched by the user from the task screen: one that may
// merge alone can be made to need a person, and back; one the project's
// rules keep human stays so, and the user is told why.

/** A task built and published as `publishing`, its pull request in review. */
async function publishedTask(factory, publishing) {
  factory.scriptAgent({ publishing: [publishing] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await expect.poll(() => factory.status('add-due-dates').phase).toBe('ready-to-build')
  factory.cli('build', 'add-due-dates')
}

function routeRequest(page) {
  return page.waitForRequest((request) => request.method() === 'POST' && request.url().endsWith('/tasks/add-due-dates/route'))
}

test('the user makes a pull request need a person, then lets it merge alone again', async ({ page, factory }) => {
  // The pull request waits for its CI, and is watched only when the user acts.
  factory.setReviewPollSecs(3600)
  factory.holdCi()
  await publishedTask(factory, 'publish')
  await page.goto('/')
  const pullRequests = page.getByRole('region', { name: 'Pull requests' })
  await expect(pullRequests.getByText('watching for CI and review comments')).toBeVisible({ timeout: 30_000 })
  await pullRequests.getByRole('button', { name: 'Add due dates' }).click()
  await page.getByRole('navigation', { name: 'Documents' }).getByRole('button', { name: /^Route/ }).click()
  const route = page.getByRole('region', { name: 'Route' })
  await expect(route.getByText('Merges alone', { exact: true })).toBeVisible()

  const toHuman = routeRequest(page)
  await route.getByRole('button', { name: 'Needs a person' }).click()
  expect((await toHuman).postDataJSON()).toEqual({ route: 'human' })
  await expect(route.getByText('Needs a person (set by you)', { exact: true })).toBeVisible()
  expect(factory.status('add-due-dates').route).toMatchObject({ kind: 'human', set_by_person: true })

  const toAuto = routeRequest(page)
  await route.getByRole('button', { name: 'Can merge alone' }).click()
  expect((await toAuto).postDataJSON()).toEqual({ route: 'auto' })
  await expect(route.getByText('Merges alone (set by you)', { exact: true })).toBeVisible()
  expect(factory.status('add-due-dates').route).toMatchObject({ kind: 'auto', set_by_person: true })
})

test('a pull request above the project\'s complexity limit stays with a person', async ({ page, factory }) => {
  await publishedTask(factory, 'publish-medium')
  await page.goto('/')
  const waiting = page.getByRole('region', { name: 'Needs you' })
  await expect(waiting.getByText(/^Pull request #\d+ waits for your approval/)).toBeVisible({ timeout: 30_000 })
  await waiting.getByRole('button', { name: 'Add due dates' }).click()
  await page.getByRole('navigation', { name: 'Documents' }).getByRole('button', { name: /^Route/ }).click()
  const route = page.getByRole('region', { name: 'Route' })
  await expect(route.getByText('Needs a person', { exact: true })).toBeVisible()

  const toAuto = routeRequest(page)
  await route.getByRole('button', { name: 'Can merge alone' }).click()
  expect((await toAuto).postDataJSON()).toEqual({ route: 'auto' })
  await expect(page.getByRole('status').filter({ hasText: 'complexity medium is above auto_merge = low' })).toBeVisible()
  await expect(route.getByText('Needs a person', { exact: true })).toBeVisible()
  expect(factory.status('add-due-dates')).toMatchObject({ phase: 'review', route: { kind: 'human' } })
})
