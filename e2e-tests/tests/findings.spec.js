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

test('a finding decided as "fix" is fixed and the pull request waits for a person', async ({ page, factory }) => {
  await approvedTask(factory)
  await page.goto('/')

  const waiting = page.getByRole('region', { name: 'Needs you' })
  await expect(waiting.getByText(/^1 finding to decide/)).toBeVisible()
  await waiting.getByRole('button', { name: 'Decide 1 finding' }).click()

  const decide = page.getByRole('heading', { name: '1 finding needs your decision' })
  await expect(decide).toBeVisible()
  // The task's change is a document, read while the findings stay in the card above.
  const documents = page.getByRole('navigation', { name: 'Documents' })
  await documents.getByRole('button', { name: 'Proposal' }).click()
  await expect(page.getByRole('article', { name: 'Proposal' }).getByRole('heading', { name: 'proposal.md' })).toBeVisible()
  await expect(documents.getByRole('button', { name: /^(Design|Specs|Tasks)/ })).toHaveCount(0)
  await expect(decide).toBeVisible()
  const finding = page.getByRole('group', { name: /Due dates in the past are accepted/ })
  await expect(finding.getByText('A task can be created already overdue.')).toBeVisible()
  await expect(finding.getByRole('radio', { name: /Leave it.*recommended/ })).toBeChecked()
  await finding.getByRole('radio', { name: 'Fix it' }).check()
  await page.getByRole('button', { name: 'Send decisions, resume verification' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Decisions sent. An agent resumed verification.' })).toBeVisible()

  // A fresh agent fixes it, verification passes and the pull request opens;
  // a finding a person decided keeps it from merging alone.
  await expect(waiting.getByText(/^Pull request #\d+ waits for your approval/)).toBeVisible()
  await waiting.getByRole('button', { name: 'Add due dates' }).click()
  await page.getByRole('navigation', { name: 'Documents' }).getByRole('button', { name: /^Route/ }).click()
  await expect(page.getByRole('region', { name: 'Route' }).getByText('finding F1 needed a decision')).toBeVisible()
  await page.getByRole('navigation', { name: 'Documents' }).getByRole('button', { name: /^Findings/ }).click()
  const report = page.getByRole('list', { name: 'Findings of verification' })
  await expect(page.getByRole('heading', { name: 'Findings of verification · 1' })).toBeVisible()
  await expect(report.getByRole('listitem').filter({ hasText: 'Due dates in the past are accepted' })).toContainText('Fixed')
})

test('a finding decided as "amend plan" amends the plan and the task goes on to publishing', async ({ page, factory }) => {
  await approvedTask(factory)
  await page.goto('/')

  const waiting = page.getByRole('region', { name: 'Needs you' })
  await waiting.getByRole('button', { name: 'Decide 1 finding' }).click()
  await page.getByRole('radio', { name: 'Amend plan' }).check()
  await page.getByRole('button', { name: 'Send decisions, resume verification' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Decisions sent. An agent resumed verification.' })).toBeVisible()

  await expect(waiting.getByText(/^Pull request #\d+ waits for your approval/)).toBeVisible()
  await waiting.getByRole('button', { name: 'Add due dates' }).click()
  await page.getByRole('navigation', { name: 'Documents' }).getByRole('button', { name: /^Findings/ }).click()
  const report = page.getByRole('list', { name: 'Findings of verification' })
  await expect(report.getByRole('listitem').filter({ hasText: 'Due dates in the past are accepted' })).toContainText('Fixed')
})

test('a finding decided as "change the plan" sends the task back to planning', async ({ page, factory }) => {
  await approvedTask(factory)
  await page.goto('/')

  const waiting = page.getByRole('region', { name: 'Needs you' })
  await waiting.getByRole('button', { name: 'Decide 1 finding' }).click()
  await page.getByRole('radio', { name: 'The scope must change, plan again' }).check()
  await expect(page.getByText('A plan change sends the task back to Planning.')).toBeVisible()
  await page.getByRole('button', { name: 'Send decisions, plan again' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Decisions sent. The task is back in Planning.' })).toBeVisible()

  // The agent sends the task back to planning, which waits for the user to
  // decide how the plan must change.
  const reason = 'the plan must answer: Due dates in the past are accepted'
  await expect(waiting.getByText(/^Sent back from [A-Za-z ]*: the plan must change/)).toBeVisible()
  await waiting.getByRole('button', { name: 'Decide', exact: true }).click()

  await expect(page.getByRole('heading', { level: 1, name: 'Sent back from Verification: the plan must change' })).toBeVisible()
  const toDecide = page.locator('section', { has: page.getByRole('heading', { name: 'To decide' }) })
  await expect(toDecide.getByText(reason)).toBeVisible()
  await expect(page.getByRole('list', { name: 'Phases' }).locator('[aria-current="step"]')).toContainText('Planning')

  await page.getByRole('navigation', { name: 'Documents' }).getByRole('button', { name: /^Sessions and logs/ }).click()
  const sessions = page.getByRole('article', { name: 'Sessions and logs' })
  const verifying = sessions.getByRole('listitem').filter({ hasText: 'Verification agent:' }).first()
  await verifying.getByRole('button', { name: 'Open log' }).click()
  const log = page.getByRole('dialog', { name: 'Agent session' })
  await expect(log.getByText(/-verification(-\d+)?\.jsonl$/)).toBeVisible()
  await log.getByRole('button', { name: 'Close' }).click()

  await page.getByLabel('Your decision for the planner').fill('Due dates in the past are allowed: tasks can be logged late.')
  await page.getByRole('button', { name: 'Send decision, plan again' }).click()
  await expect(page.getByRole('status').filter({ hasText: 'Decision sent. An agent resumed planning.' })).toBeVisible()

  await waiting.getByRole('button', { name: 'Review plan' }).click()
  const plan = page.getByRole('article', { name: 'Proposal' })
  await expect(plan.getByText('the plan must answer: Due dates in the past are accepted')).toBeVisible()
  await expect(plan.getByText('Due dates in the past are allowed: tasks can be logged late.')).toBeVisible()
})
