import { test, expect } from '../helpers/fixtures.js'

// A Running card whose agent is at work shows the last tool calls and messages of
// its log, and nothing once the agent is done.

test("a running agent's card shows its live tail", async ({ page, factory }) => {
  factory.scriptAgent({ planning: ['tools-and-hold'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await page.goto('/')

  const card = page.getByRole('region', { name: 'Running' }).getByRole('article')
  const tail = card.getByRole('list', { name: 'Live tail' })
  await expect(tail.getByRole('listitem')).toHaveText(['Read src/todo.rs', 'Bash cargo test'])

  factory.release('planning')

  await expect(page.getByRole('region', { name: 'Needs you' }).getByRole('button', { name: 'Review plan' })).toBeVisible()
  await expect(page.getByRole('list', { name: 'Live tail' })).toHaveCount(0)
})
