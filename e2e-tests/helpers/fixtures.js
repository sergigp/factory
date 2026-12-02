import { test as base, expect } from '@playwright/test'
import { writeFileSync } from 'node:fs'
import { startFactory } from './factory.js'

/**
 * Every spec imports `test`/`expect` from here instead of
 * `@playwright/test`, so each test:
 *
 * - gets a factory of its own (`factory`): a temp directory, a repository,
 *   `factory serve` on a free port, the scripted agent and the fake `gh`
 *   (see factory.js); the page's `baseURL` is that server, which serves the
 *   board at `/`;
 * - fails on an uncaught page error, which no assertion would notice;
 * - attaches the server's and the agents' logs when it fails.
 */
export const test = base.extend({
  factory: async ({}, use, testInfo) => {
    const factory = await startFactory()
    await use(factory)
    if (testInfo.status !== testInfo.expectedStatus) {
      // Kept next to the trace, under test-results/.
      for (const [name, body] of Object.entries(factory.logs())) {
        const path = testInfo.outputPath(`${name}.log`)
        writeFileSync(path, body)
        await testInfo.attach(`${name}.log`, { path, contentType: 'text/plain' })
      }
    }
    await factory.stop()
  },
  baseURL: async ({ factory }, use) => use(factory.url),

  page: async ({ page }, use) => {
    const errors = []
    page.on('pageerror', (error) => errors.push(error))
    await use(page)
    expect(errors, 'uncaught errors in the page').toEqual([])
  },
})

export { expect }
