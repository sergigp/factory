import { test, expect } from '../helpers/fixtures.js'

// Verification stops on a finding only a human can decide on; the decision
// is made on the board, and the task goes on from there.

/** A task approved and on its way, whose verification finds something. */
async function approvedTask(factory) {
  factory.scriptAgent({ verification: ['finding'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await expect.poll(() => factory.status('add-due-dates').phase).toBe('ready-to-build')
  factory.cli('build', 'add-due-dates')
}

test('a finding decided as "fix" is fixed and the task is published', async ({ page, factory }) => {
  await approvedTask(factory)
  await page.goto('/')

  const waiting = page.getByRole('region', { name: 'Waiting on you' })
  await expect(waiting.getByText('Verification found 1 thing that needs your decision.')).toBeVisible()
  await expect(page.getByRole('region', { name: 'Verification' }).getByText('Waiting on you: 1 finding to decide')).toBeVisible()
  await waiting.getByRole('button', { name: 'Decide' }).click()

  const decide = page.getByRole('heading', { name: '1 finding needs your decision' })
  await expect(decide).toBeVisible()
  // The task's change stays in view, below the findings.
  const change = page.getByRole('region', { name: 'Change' })
  await expect(change.getByRole('tab')).toHaveText(['proposal.md'])
  expect((await change.boundingBox()).y).toBeGreaterThan((await decide.boundingBox()).y)
  const finding = page.getByRole('group', { name: /Due dates in the past are accepted/ })
  await expect(finding.getByText('A task can be created already overdue.')).toBeVisible()
  await expect(finding.getByRole('radio', { name: /Leave it.*recommended/ })).toBeChecked()
  await finding.getByRole('radio', { name: 'Fix it' }).check()
  await page.getByRole('button', { name: 'Send decisions, resume verification' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Decisions sent. An agent resumed verification.' })).toBeVisible()

  // A fresh agent fixes it, verification passes and the pull request opens.
  const published = page.getByRole('region', { name: 'Published' })
  await expect(published.getByText('Pull request is open. Review and merge it on GitHub.')).toBeVisible()
  await published.getByRole('button', { name: 'Add due dates' }).click()
  const report = page.getByRole('table')
  await expect(page.getByRole('heading', { name: 'Findings of verification · 1' })).toBeVisible()
  await expect(report.getByRole('row', { name: /Due dates in the past are accepted.*Fixed/ })).toBeVisible()
})

test('a finding decided as "change the plan" sends the task back to planning', async ({ page, factory }) => {
  await approvedTask(factory)
  await page.goto('/')

  const waiting = page.getByRole('region', { name: 'Waiting on you' })
  await waiting.getByRole('button', { name: 'Decide' }).click()
  await page.getByRole('radio', { name: 'The code is right, change the plan' }).check()
  await expect(page.getByText('A plan change sends the task back to Planning.')).toBeVisible()
  await page.getByRole('button', { name: 'Send decisions, plan again' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Decisions sent. The task is back in Planning.' })).toBeVisible()

  // The agent sends the task back to planning, which waits for the user to
  // say how the plan must change.
  await expect(
    waiting.getByText('Stopped in Planning: plan gap: the plan must answer: Due dates in the past are accepted.'),
  ).toBeVisible()
  await waiting.getByRole('button', { name: 'See what failed' }).click()
  await page.getByLabel('Comment for the agent (optional)').fill('Due dates in the past are allowed: tasks can be logged late.')
  await page.getByRole('button', { name: 'Answer and resume planning' }).click()

  await waiting.getByRole('button', { name: 'Review plan' }).click()
  const plan = page.getByRole('tabpanel')
  await expect(plan.getByText('the plan must answer: Due dates in the past are accepted')).toBeVisible()
  await expect(plan.getByText('Due dates in the past are allowed: tasks can be logged late.')).toBeVisible()
})
