import { test, expect } from '../helpers/fixtures.js'

// When Claude's usage limit is reached, the factory counts nothing against
// the task, waits for the limit to reset, and the board says until when. A
// user who resumes the scheduler gets it going again at once.

test('the factory waits for the usage limit and starts again when resumed', async ({ page, factory }) => {
  factory.scriptAgent({ planning: ['usage-limit', 'plan'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await page.goto('/')

  // The task waits in the Queue for a free agent: the usage limit holds it there.
  const queue = page.getByRole('region', { name: 'Queue' })
  await expect(queue.getByRole('button', { name: 'Add due dates', exact: true })).toBeVisible()
  const history = factory.cli('history', 'add-due-dates')
  expect(history).toContain('agent started')
  expect(history).not.toContain('agent stalled')

  factory.cliIn(factory.paths.root, ['scheduler', 'resume'])

  const needsYou = page.getByRole('region', { name: 'Needs you' })
  await expect(needsYou.getByText(/^The plan is written and needs your approval/)).toBeVisible()
})
