import { test, expect } from '../helpers/fixtures.js'

// A task's whole way through the factory, driven from the board as a user:
// every move that is the human's is made in the page, every other is made
// by the scheduled agents, and the board follows on its own.
test('a task goes from the board to a published pull request and is closed', async ({ page, factory, context }) => {
  factory.scriptAgent({ planning: ['ask', 'plan'] })
  // Building runs on settings of its own; every other phase on [agent]'s.
  factory.setPhaseAgent('building', { model: 'sonnet', effort: 'medium', mcp_servers: [] })
  await page.goto('/')

  await expect(page.getByRole('heading', { name: 'No tasks in todo-cli yet' })).toBeVisible()
  await page.getByRole('button', { name: 'Add the first task' }).click()
  const dialog = page.getByRole('dialog', { name: 'New task' })
  await dialog.getByLabel('What do you want?').fill('Add due dates to tasks')
  await dialog.getByLabel('Short name (optional)').fill('add-due-dates')
  await dialog.getByRole('button', { name: 'Add to backlog' }).click()
  await expect(dialog).toBeHidden()

  const backlog = page.getByRole('region', { name: 'Backlog' })
  await expect(backlog.getByRole('button', { name: 'Add due dates to tasks' })).toBeVisible()
  await backlog.getByRole('button', { name: 'Start planning' }).click()

  // The planner asks; the task waits on the human.
  const waiting = page.getByRole('region', { name: 'Waiting on you' })
  await expect(waiting.getByText('The planner has 1 question for you.')).toBeVisible()
  await waiting.getByRole('button', { name: 'Answer 1 question' }).click()
  await expect(page.getByRole('heading', { name: 'The agent has 1 question' })).toBeVisible()
  const question = page.getByRole('group', { name: /Where should due dates be stored\?/ })
  await expect(question.getByRole('radio', { name: /In the task file.*recommended/ })).toBeChecked()
  await question.getByRole('radio', { name: /In a table of their own/ }).check()
  await page.getByRole('button', { name: 'Send answers, resume planning' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Answers sent. An agent resumed planning.' })).toBeVisible()

  // Planning goes on with the answer, and the plan waits for a verdict.
  await expect(waiting.getByText('The plan is written and needs your approval before anything is built.')).toBeVisible()
  await waiting.getByRole('button', { name: 'Review plan' }).click()
  const plan = page.getByRole('tabpanel', { name: 'Plan' })
  await expect(plan.getByRole('heading', { name: 'Plan for add-due-dates' })).toBeVisible()
  await expect(plan.getByText('Where should due dates be stored? In a table of their own')).toBeVisible()
  await page.getByRole('button', { name: 'Approve plan, start building' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Plan approved. An agent started building.' })).toBeVisible()

  // Building, verification and publishing run by themselves.
  const published = page.getByRole('region', { name: 'Published' })
  await expect(published.getByText('Pull request is open. Review and merge it on GitHub.')).toBeVisible()
  await expect(waiting).toBeHidden()
  const pull = factory.pullRequest('add-due-dates')
  expect(pull).toMatchObject({ state: 'OPEN', title: 'Add due dates to tasks' })

  // Building's agent was started with its own settings, planning's with none.
  expect(factory.agentArguments('building').slice(-5)).toEqual(['--model', 'sonnet', '--effort', 'medium', '--strict-mcp-config'])
  expect(factory.agentArguments('planning')).not.toContain('--model')
  expect(factory.sessionRecords('add-due-dates', 'building')[0]).toEqual({
    type: 'factory_session',
    phase: 'building',
    model: 'sonnet',
    effort: 'medium',
    tools: null,
    mcp_servers: [],
  })

  // The pull request's link opens it.
  await context.route('https://github.com/**', (route) => route.fulfill({ body: 'the pull request' }))
  const opened = page.waitForEvent('popup')
  await published.getByRole('button', { name: 'Open pull request' }).click()
  expect((await opened).url()).toBe(pull.url)

  // The task's page shows it too, with the way it came.
  await published.getByRole('button', { name: 'Add due dates to tasks' }).click()
  await expect(page.getByText(pull.url)).toBeVisible()
  const latest = page.getByRole('list', { name: 'Latest activity' })
  await expect(latest.getByText('Moved to Published.')).toBeVisible()
  const phase = page.getByRole('region', { name: 'Phase' })
  await expect(phase.getByText('Published', { exact: true }).first()).toBeVisible()
  await expect(phase.getByText(/^In this phase: (just now|\d+m)$/)).toBeVisible()

  // All its activity, its questions and an agent's log, in their tabs.
  await page.getByRole('button', { name: 'See all activity' }).click()
  const activity = page.getByRole('tabpanel', { name: 'Activity' })
  await expect(activity.getByText('You approved the plan.')).toBeVisible()
  await expect(activity.getByText('Task added to the backlog.')).toBeVisible()
  const today = activity.getByRole('region', { name: 'Today' })
  const planning = today.getByRole('listitem').filter({ hasText: 'Planning agent ·' }).first()
  await expect(planning).toBeVisible()
  await page.getByRole('tab', { name: 'Questions · 1' }).click()
  const questions = page.getByRole('tabpanel', { name: 'Questions' })
  await expect(questions.getByRole('listitem').filter({ hasText: 'Where should due dates be stored?' })).toContainText('In a table of their own')
  await page.getByRole('tab', { name: 'Activity' }).click()
  await planning.getByRole('button', { name: 'Open log' }).click()
  await expect(page.getByRole('dialog', { name: 'Agent session' })).toBeVisible()
  await expect(page.getByRole('tab', { name: 'Logs' })).toHaveAttribute('aria-selected', 'true')
  await page.getByRole('dialog', { name: 'Agent session' }).getByRole('button', { name: 'Close' }).click()
  await page.getByRole('button', { name: 'Board' }).click()

  // Not merged yet: the factory says so and keeps the task.
  await published.getByRole('button', { name: 'Close if merged' }).click()
  await expect(
    page.getByRole('status').filter({ hasText: 'Not merged yet. Merge the pull request on GitHub, then close the task.' }),
  ).toBeVisible()
  await expect(published.getByRole('button', { name: 'Add due dates to tasks' })).toBeVisible()

  factory.merge('add-due-dates')
  await published.getByRole('button', { name: 'Close if merged' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Pull request merged. Task closed.' })).toBeVisible()
  const closed = page.getByRole('region', { name: 'Closed' })
  await expect(closed.getByRole('button', { name: 'Add due dates to tasks' })).toBeVisible()
  await expect(closed.getByText(/^Closed \d/)).toBeVisible()
  expect(factory.status('add-due-dates')).toMatchObject({ phase: 'closed', worktree: null })
})
