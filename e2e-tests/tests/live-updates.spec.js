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
  const backlog = page.getByRole('region', { name: 'Backlog' })
  await expect(backlog.getByRole('button', { name: 'Add due dates' })).toBeVisible()
  factory.cli('plan', 'add-due-dates')

  // The scheduler's agent works on it, and the card says so.
  const planning = page.getByRole('region', { name: 'Planning' })
  await expect(planning.getByText('Agent is planning')).toBeVisible()
  // With the time the task has spent in its phase, from the server's clock.
  await expect(planning.getByText('Agent is planning · <1 min', { exact: true })).toBeVisible()
  await expect(page.getByRole('region', { name: 'Backlog, no tasks' })).toBeVisible()

  // Its page waits for the agent too.
  await planning.getByRole('button', { name: 'Add due dates' }).click()
  await expect(page.getByRole('heading', { name: 'Agent is planning' })).toBeVisible()
  await expect(page.getByText('This page updates when the agent is done.')).toBeVisible()

  factory.release('planning')
  await expect(page.getByRole('tabpanel', { name: 'Plan' }).getByRole('heading', { name: 'Plan for add-due-dates' })).toBeVisible()
  await expect(page.getByRole('button', { name: 'Approve plan, start building' })).toBeVisible()

  await page.getByRole('button', { name: 'Board' }).click()
  await expect(page.getByRole('region', { name: 'Ready to build' }).getByText('Waiting on you: approve the plan')).toBeVisible()
  await expect(page.getByRole('region', { name: 'Waiting on you' }).getByRole('button', { name: 'Review plan' })).toBeVisible()

  // Another client sends the plan back; the board sees planning start again.
  factory.scriptAgent({ planning: ['hold'] })
  factory.cli('feedback', 'add-due-dates', 'Store them in UTC.')
  await expect(planning.getByText('Agent is planning')).toBeVisible()
  await expect(page.getByRole('region', { name: 'Ready to build, no tasks' })).toBeVisible()
  factory.release('planning')
  await expect(page.getByRole('region', { name: 'Ready to build' }).getByRole('button', { name: 'Add due dates' })).toBeVisible()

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
  await expect(page.getByRole('region', { name: 'Backlog' }).getByRole('button', { name: 'Add due dates' })).toBeVisible({
    timeout: 10_000,
  })
  expect(await page.evaluate(() => window.loadedOnce)).toBe(true)
})

test('the board replaces an event stream that went silent', async ({ page, factory }) => {
  const revive = await openBoardOnDeadStream(page)

  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  revive()

  // The stream is taken for dead after 30 seconds of silence.
  await expect(page.getByRole('region', { name: 'Backlog' }).getByRole('button', { name: 'Add due dates' })).toBeVisible({
    timeout: 40_000,
  })
  expect(await page.evaluate(() => window.loadedOnce)).toBe(true)
})
