import { test, expect } from '../helpers/fixtures.js'

// A plan as the board shows it, drawn by the real diagram library in a real
// browser: tables, diagrams, a diagram that cannot be drawn, and diagrams
// whose text tries to run a script or navigate.

test("a plan's table and diagrams are drawn, and a broken diagram shows its source", async ({ page, factory }) => {
  await openRichPlan(page, factory)
  const plan = page.getByRole('article', { name: 'Proposal' })

  const table = plan.getByRole('table')
  await expect(table.getByRole('columnheader')).toHaveText(['Module', 'Change'])
  await expect(table.getByRole('row')).toHaveText(['ModuleChange', 'domainnew', 'serverchanged'])

  const modules = plan.getByRole('figure', { name: 'Modules touched' })
  await expect(modules.locator('svg')).toBeVisible()
  await expect(modules.locator('svg')).toContainText('settings/theme.ts')
  await expect(modules.locator('svg')).toContainText('packages/domain')

  await expect(plan.getByText(/^This diagram could not be drawn: .+/)).toBeVisible()
  await expect(plan.locator('pre code').filter({ hasText: 'flowchat LR' })).toBeVisible()

  await modules.getByRole('button', { name: 'Show source' }).click()
  await expect(modules.locator('pre code')).toContainText('classDef new fill:#d4f5d4')
  await modules.getByRole('button', { name: 'Show diagram' }).click()

  await modules.getByRole('button', { name: 'Full size' }).click()
  const dialog = page.getByRole('dialog', { name: 'Modules touched' })
  await expect(dialog.locator('svg')).toContainText('settings/theme.ts')
  await expect(dialog.getByText('100%', { exact: true })).toBeVisible()
  await dialog.getByRole('button', { name: 'Zoom in' }).click()
  await expect(dialog.getByText('125%', { exact: true })).toBeVisible()
  await page.keyboard.press('Escape')
  await expect(dialog).toBeHidden()
})

test('a diagram cannot run a script or navigate', async ({ page, factory }) => {
  await openRichPlan(page, factory)
  const untrusted = page.getByRole('article', { name: 'Proposal' }).getByRole('figure', { name: 'Untrusted labels' })
  await expect(untrusted.locator('svg')).toBeVisible()
  const url = page.url()

  await untrusted.getByText('elsewhere').click()

  await expect(untrusted.locator('img')).toHaveCount(0)
  await expect(untrusted.locator('svg')).toContainText('<img src="x">')
  expect(await page.evaluate(() => window.__pwned)).toBeUndefined()
  expect(page.url()).toBe(url)
  await expect(untrusted).toBeVisible()
})

test('the board does not load the diagram library', async ({ page, factory }) => {
  const scripts = []
  page.on('request', (request) => request.resourceType() === 'script' && scripts.push(request.url()))
  await openRichPlan(page, factory, { beforeOpening: () => expect(scripts.filter(isDiagramLibrary)).toEqual([]) })

  await expect(page.getByRole('article', { name: 'Proposal' }).getByRole('figure', { name: 'Modules touched' })).toBeVisible()
  expect(scripts.filter(isDiagramLibrary)).not.toEqual([])
})

function isDiagramLibrary(url) {
  return /\/assets\/mermaid/.test(url)
}

// A task planned by the agent with the rich plan, opened on its plan from the board.
async function openRichPlan(page, factory, { beforeOpening = () => {} } = {}) {
  factory.scriptAgent({ planning: ['rich-plan'] })
  factory.cli('add', 'Switch between light and dark', '--slug', 'light-theme')
  factory.cli('plan', 'light-theme')
  await page.goto('/')
  const waiting = page.getByRole('region', { name: 'Needs you' })
  await expect(waiting.getByText(/^The plan waits for your approval/)).toBeVisible()
  beforeOpening()
  await waiting.getByRole('button', { name: 'Review plan' }).click()
  await expect(page.getByRole('article', { name: 'Proposal' }).getByRole('heading', { name: 'Plan for light-theme' })).toBeVisible()
}
