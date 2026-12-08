import { test, expect } from '../helpers/fixtures.js'

// The board follows the server's event stream: what an agent or another
// client does shows up without the page being loaded again.

test('the board follows an agent and another client without a reload', async ({ page, factory }) => {
  factory.scriptAgent({ planning: ['hold', 'plan'] })
  await page.goto('/')
  await expect(page.getByRole('heading', { name: 'No tasks in todo-cli yet' })).toBeVisible()
  // Gone if the page is loaded again.
  await page.evaluate(() => {
    window.loadedOnce = true
  })

  // Another client adds and plans a task.
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  const notStarted = page.getByRole('region', { name: 'Not started' })
  await expect(notStarted.getByRole('button', { name: 'Add due dates' })).toBeVisible()
  factory.cli('plan', 'add-due-dates')

  // The scheduler's agent works on it, and its Running card says so.
  const running = page.getByRole('region', { name: 'Running' })
  await expect(running.getByText('agent running')).toBeVisible()
  // With the time the agent has run, from the server's clock.
  await expect(running.getByText('<1 m', { exact: true })).toBeVisible()
  await expect(notStarted).toHaveCount(0)

  // Its page waits for the agent too.
  await running.getByRole('button', { name: 'Add due dates' }).click()
  const atWork = page.getByRole('region', { name: 'Agent running' })
  await expect(atWork.getByText(/^Planning agent running/)).toBeVisible()
  await expect(atWork.getByText("You'll be asked if the planner has questions, then to approve the plan.")).toBeVisible()

  factory.release('planning')
  await expect(page.getByRole('article', { name: 'Proposal' }).getByRole('heading', { name: 'Plan for add-due-dates' })).toBeVisible()
  await expect(page.getByRole('button', { name: 'Approve plan, start building' })).toBeVisible()

  await page.getByRole('navigation', { name: 'Breadcrumb' }).getByRole('button', { name: '‹ Board' }).click()
  const needsYou = page.getByRole('region', { name: 'Needs you' })
  await expect(needsYou.getByText(/^The plan waits for your approval/)).toBeVisible()
  await expect(needsYou.getByRole('button', { name: 'Build' })).toBeVisible()
  await expect(needsYou.getByRole('button', { name: 'Review plan' })).toBeVisible()

  // Another client sends the plan back; the board sees planning start again.
  factory.scriptAgent({ planning: ['hold'] })
  factory.cli('feedback', 'add-due-dates', 'Store them in UTC.')
  await expect(running.getByText('agent running')).toBeVisible()
  await expect(needsYou).toHaveCount(0)
  factory.release('planning')
  await expect(needsYou.getByRole('button', { name: 'Add due dates' })).toBeVisible()

  expect(await page.evaluate(() => window.loadedOnce)).toBe(true)
})

// A laptop that sleeps or loses its network misses events: the board
// connects again and reads what it missed.

/** Opens the board on an event stream that never answers, as one left
 * dead by sleep: the browser neither errors nor reconnects by itself, so
 * only the app can notice it and open another. Returns how to let the
 * streams opened from then on through; the dead one stays dead. */
async function openBoardOnDeadStream(page) {
  let dead = true
  await page.route('**/api/v1/events', (route) => (dead ? undefined : route.continue()))
  await page.goto('/')
  await expect(page.getByRole('heading', { name: 'No tasks in todo-cli yet' })).toBeVisible()
  // Gone if the page is loaded again.
  await page.evaluate(() => {
    window.loadedOnce = true
  })
  return () => {
    dead = false
  }
}

test('the board catches up when the network comes back', async ({ page, context, factory }) => {
  const revive = await openBoardOnDeadStream(page)

  await context.setOffline(true)
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  revive()
  await context.setOffline(false)

  // Well before the stream would be taken for dead: the wake did it.
  await expect(page.getByRole('region', { name: 'Not started' }).getByRole('button', { name: 'Add due dates' })).toBeVisible({
    timeout: 10_000,
  })
  expect(await page.evaluate(() => window.loadedOnce)).toBe(true)
})

test('the board replaces an event stream that went silent', async ({ page, factory }) => {
  const revive = await openBoardOnDeadStream(page)

  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  revive()

  // The stream is taken for dead after 30 seconds of silence.
  await expect(page.getByRole('region', { name: 'Not started' }).getByRole('button', { name: 'Add due dates' })).toBeVisible({
    timeout: 40_000,
  })
  expect(await page.evaluate(() => window.loadedOnce)).toBe(true)
})
