import { test, expect } from '../helpers/fixtures.js'

// A session's log that cannot be followed is read whole instead, to say why:
// the server answers, so it is the stream that stopped.

test('a log whose stream fails is read whole and the dialog says the stream stopped', async ({ page, factory }) => {
  // No log can be followed: every stream fails at once.
  await page.route((url) => url.pathname.endsWith('/logs') && url.searchParams.get('follow') === 'true', (route) => route.abort())
  factory.scriptAgent({ planning: ['tools-and-hold'] })
  factory.cli('add', 'Add due dates', '--slug', 'add-due-dates')
  factory.cli('plan', 'add-due-dates')
  await page.goto('/')
  const running = page.getByRole('region', { name: 'Running' })
  await expect(running.getByText('agent running')).toBeVisible()

  const read = page.waitForRequest((request) => {
    const url = new URL(request.url())
    return (
      request.method() === 'GET' &&
      url.pathname.endsWith('/tasks/add-due-dates/logs') &&
      url.searchParams.has('name') &&
      !url.searchParams.has('follow')
    )
  })
  await running.getByRole('button', { name: 'Full log' }).click()
  expect(new URL((await read).url()).searchParams.get('name')).toMatch(/-planning\.jsonl$/)
  const dialog = page.getByRole('dialog', { name: 'Agent session' })
  await expect(dialog.getByText(`the factory server at ${factory.url} stopped sending the log`)).toBeVisible()
  factory.release('planning')
})
