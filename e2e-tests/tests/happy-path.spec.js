import { test, expect } from '../helpers/fixtures.js'

// A task's whole way through the factory, driven from the board as a user:
// every move that is the human's is made in the page, every other is made
// by the scheduled agents, and the board follows on its own.
test('a task goes from the board to a pull request the factory merges, and is closed', async ({ page, factory }) => {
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

  const notStarted = page.getByRole('region', { name: 'Not started' })
  await expect(notStarted.getByRole('button', { name: '#1 Add due dates to tasks' })).toBeVisible()
  // Each phase label has its own phase's ground.
  await expect(notStarted.getByText('Backlog', { exact: true })).toHaveCSS('background-color', 'rgb(226, 233, 242)')
  await notStarted.getByRole('button', { name: 'Plan', exact: true }).click()

  // The Activity column lists the task's moves; a row opens its task.
  const activityRows = page.getByRole('region', { name: 'Activity' }).getByRole('listitem')
  const planned = activityRows.filter({ hasText: 'Backlog → Planning' }).first()
  await expect(planned).toBeVisible()
  await expect(planned.getByText('Planning', { exact: true }).first()).toHaveCSS('background-color', 'rgb(236, 227, 250)')
  await activityRows.first().getByRole('button', { name: /#1 / }).click()
  await expect(page.getByRole('region', { name: 'Not started' })).toBeHidden()
  await page.getByRole('button', { name: 'Board' }).click()

  // The planner asks; the task waits on the human.
  const waiting = page.getByRole('region', { name: 'Needs you' })
  await expect(waiting.getByText(/^1 question from the planner/)).toBeVisible()
  await waiting.getByRole('button', { name: 'Answer 1 question' }).click()
  await expect(page.getByRole('heading', { name: 'The agent has 1 question' })).toBeVisible()
  const question = page.getByRole('group', { name: /Where should due dates be stored\?/ })
  await expect(question.getByRole('radio', { name: /In the task file.*recommended/ })).toBeChecked()
  await question.getByRole('radio', { name: /In a table of their own/ }).check()
  await page.getByRole('button', { name: 'Send answers, resume planning' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Answers sent. An agent resumed planning.' })).toBeVisible()

  // Planning goes on with the answer, and the plan waits for a verdict.
  await expect(waiting.getByText(/^The plan waits for your approval/)).toBeVisible()
  await waiting.getByRole('button', { name: 'Review plan' }).click()
  const plan = page.getByRole('tabpanel', { name: 'Plan' })
  await expect(plan.getByRole('heading', { name: 'Plan for add-due-dates' })).toBeVisible()
  await expect(plan.getByText('Where should due dates be stored? In a table of their own')).toBeVisible()
  await page.getByRole('button', { name: 'Approve plan, start building' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Plan approved. An agent started building.' })).toBeVisible()

  // Building, verification and publishing run by themselves; the pull
  // request is low, so it merges alone once the factory sees it green.
  const closed = page.getByRole('region', { name: 'Done today' })
  await expect(closed.getByRole('button', { name: 'Add due dates to tasks' })).toBeVisible()
  await expect(closed.getByRole('listitem').getByText('Merged', { exact: true })).toBeVisible()
  await expect(closed.getByRole('link', { name: /^PR #\d+ ↗$/ })).toBeVisible()
  await expect(waiting).toBeHidden()
  const pull = factory.pullRequest('add-due-dates')
  expect(pull).toMatchObject({ state: 'MERGED', title: 'Add due dates to tasks', merged_with: 'squash', labels: ['route:auto'] })
  expect(factory.status('add-due-dates')).toMatchObject({ phase: 'closed', worktree: null })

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

  // The task's page shows the way it came, through review and merging.
  await closed.getByRole('button', { name: 'Add due dates to tasks' }).click()
  await expect(page.getByRole('link', { name: /^PR #\d+ ↗$/ })).toHaveAttribute('href', pull.url)
  await page.getByRole('button', { name: 'See all activity' }).click()
  const history = page.getByRole('tabpanel', { name: 'Activity' })
  await expect(history.getByText('You approved the plan.')).toBeVisible()
  await expect(history.getByText('Task added to the backlog.')).toBeVisible()
  await expect(history.getByText(/^Moved to Review/)).toBeVisible()
  await expect(history.getByText(/^Route: merges alone/)).toBeVisible()
  await expect(history.getByText('Ready to merge: route auto.')).toBeVisible()
  await expect(history.getByText('Merged: squash.')).toBeVisible()
  await expect(page.getByRole('region', { name: 'Phase' }).getByText('Closed', { exact: true }).first()).toBeVisible()
})
