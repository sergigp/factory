import { test, expect } from '../helpers/fixtures.js'

// A build ticks its plan's tasks as it goes: the board's Running card and the task's
// change follow it without the page being loaded again.

test('the board and the task follow a build as it ticks its tasks', async ({ page, factory }) => {
  factory.scriptAgent({ planning: ['plan-with-tasks'], building: ['tick-and-hold'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await expect.poll(() => factory.status('add-due-dates').phase).toBe('ready-to-build')
  factory.cli('build', 'add-due-dates')
  await page.goto('/')

  // The card shows how far the build has got, once the agent ticked a task.
  const running = page.getByRole('region', { name: 'Running' })
  await expect(running.getByText('1/3 tasks')).toBeVisible()
  await expect(running.getByRole('progressbar', { name: 'Plan progress' })).toBeVisible()

  // The card names the agent at work; the sidebar shows the Claude usage it printed, both windows.
  await expect(running.getByText('agent running')).toBeVisible()
  await expect(running.getByRole('button', { name: 'Add due dates' })).toBeVisible()
  const usage = page.getByRole('region', { name: 'Claude usage' })
  await expect(usage).toContainText('5-hour window')
  await expect(usage).toContainText('64%')
  await expect(usage).toContainText('Weekly')
  await expect(usage).toContainText('45%')
  await expect(page.getByRole('banner')).not.toContainText('Claude usage')

  // The task's documents list the plan as proposal, design, then the task list with its progress.
  await running.getByText('1/3 tasks').click()
  const documents = page.getByRole('navigation', { name: 'Documents' })
  await expect(documents.getByRole('button', { name: /^(Proposal|Design|Tasks)/ })).toHaveText(['Proposal', 'Design', /^Tasks\s*1 of 3$/])

  // Released, the agent ticks the rest and the task leaves building.
  factory.release('building')
  await expect.poll(() => factory.status('add-due-dates').phase).not.toBe('building')
  await page.getByRole('navigation', { name: 'Screens' }).getByRole('button', { name: /^Board/ }).click()
  await expect(page.getByText(/^\d+\/\d+ tasks$/)).toHaveCount(0)
})
