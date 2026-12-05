import { test, expect } from '../helpers/fixtures.js'

// A build ticks its plan's tasks as it goes: the board's card and the task's
// change follow it without the page being loaded again.

test('the board and the task follow a build as it ticks its tasks', async ({ page, factory }) => {
  factory.scriptAgent({ planning: ['plan-with-tasks'], building: ['tick-and-hold'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await expect.poll(() => factory.status('add-due-dates').phase).toBe('ready-to-build')
  factory.cli('build', 'add-due-dates')
  await page.goto('/')

  // The card shows how far the build has got, once the agent ticked a task.
  const building = page.getByRole('region', { name: 'Building' })
  await expect(building.getByText('1 of 3 tasks done')).toBeVisible()
  const bar = building.getByRole('progressbar', { name: 'Build progress' })
  await expect(bar).toHaveAttribute('value', '1')
  await expect(bar).toHaveAttribute('max', '3')

  // The top bar names the agent at work and the Claude usage it printed.
  await expect(page.getByRole('list', { name: 'Agents at work' })).toContainText('Add due dates · building')
  await expect(page.getByText(/^Claude usage: 64% · resets \S+/)).toBeVisible()

  // The task's plan reads proposal, design, then the task list with its progress.
  await building.getByRole('button', { name: 'Add due dates' }).click()
  await page.getByRole('tab', { name: 'Plan' }).click()
  const plan = page.getByRole('tabpanel', { name: 'Plan' })
  await expect(plan.getByRole('tab')).toHaveText(['proposal.md', 'design.md', 'tasks.md · 1/3'])

  // Released, the agent ticks the rest and the task leaves building.
  factory.release('building')
  await expect.poll(() => factory.status('add-due-dates').phase).not.toBe('building')
  await page.getByRole('button', { name: 'Board' }).click()
  await expect(page.getByRole('region', { name: 'Building, no tasks' })).toBeVisible()
})
