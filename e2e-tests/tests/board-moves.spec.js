import { test, expect } from '../helpers/fixtures.js'

// The moves on the board's Needs you cards act at once, without opening the
// task: Build approves the plan, Approve and merge approves the pull
// request, and Retry sends an agent back to a stuck task.

test('Build on the board starts building the task whose plan waits', async ({ page, factory }) => {
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await page.goto('/')
  const waiting = page.getByRole('region', { name: 'Needs you' })
  await expect(waiting.getByText(/^The plan waits for your approval/)).toBeVisible()

  const built = page.waitForRequest((request) => request.method() === 'POST' && request.url().endsWith('/tasks/add-due-dates/build'))
  await waiting.getByRole('button', { name: 'Build', exact: true }).click()
  await built

  // Built, verified, published and merged alone.
  const done = page.getByRole('region', { name: 'Done recently' })
  await expect(done.getByRole('button', { name: /Add due dates/ })).toBeVisible({ timeout: 30_000 })
  expect(factory.status('add-due-dates').phase).toBe('closed')
})

test('Approve and merge on the board merges a pull request that needs a person', async ({ page, factory }) => {
  factory.scriptAgent({ publishing: ['publish-medium'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await expect.poll(() => factory.status('add-due-dates').phase).toBe('ready-to-build')
  factory.cli('build', 'add-due-dates')
  await page.goto('/')
  const waiting = page.getByRole('region', { name: 'Needs you' })
  await expect(waiting.getByText(/^Pull request #\d+ waits for your approval/)).toBeVisible({ timeout: 30_000 })

  const approved = page.waitForRequest((request) => request.method() === 'POST' && request.url().endsWith('/tasks/add-due-dates/approve'))
  await waiting.getByRole('button', { name: 'Approve and merge' }).click()
  await approved

  const done = page.getByRole('region', { name: 'Done recently' })
  await expect(done.getByRole('button', { name: /Add due dates/ })).toBeVisible({ timeout: 30_000 })
  expect(factory.pullRequest('add-due-dates')).toMatchObject({ state: 'MERGED', labels: ['route:human'] })
})

test('Retry on the board sends an agent back to a task stuck on its gate', async ({ page, factory }) => {
  // The planner skips the plan until the task is stuck, then writes it.
  factory.scriptAgent({ planning: ['skip-plan', 'skip-plan', 'skip-plan', 'plan'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await page.goto('/')
  const waiting = page.getByRole('region', { name: 'Needs you' })
  await expect(waiting.getByText(/^Agent stuck: /)).toBeVisible()

  const retried = page.waitForRequest((request) => request.method() === 'POST' && request.url().endsWith('/tasks/add-due-dates/answer'))
  await waiting.getByRole('button', { name: 'Retry' }).click()
  expect((await retried).postDataJSON()).toEqual({ answers: [], decisions: [], comment: null })

  await expect(waiting.getByText(/^The plan waits for your approval/)).toBeVisible()
  expect(factory.status('add-due-dates')).toMatchObject({ phase: 'ready-to-build', blocked: null })
})
