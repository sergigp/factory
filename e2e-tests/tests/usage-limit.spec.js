import { test, expect } from '../helpers/fixtures.js'

// When Claude's usage limit is reached, the factory counts nothing against
// the task, waits for the limit to reset, and the board says until when. A
// user who resumes the scheduler gets it going again at once.

test('the factory waits for the usage limit and starts again when resumed', async ({ page, factory }) => {
  factory.scriptAgent({ planning: ['usage-limit', 'plan'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await page.goto('/')

  const planning = page.getByRole('region', { name: 'Planning' })
  await expect(planning.getByText(/^Waiting: the Claude usage limit resets at \d{2}:\d{2}/)).toBeVisible()
  const history = factory.cli('history', 'add-due-dates')
  expect(history).toContain('agent started')
  expect(history).not.toContain('agent stalled')

  factory.cliIn(factory.paths.root, ['scheduler', 'resume'])

  const readyToBuild = page.getByRole('region', { name: 'Ready to build' })
  await expect(readyToBuild.getByText(/^Waiting on you: approve the plan/)).toBeVisible()
})
