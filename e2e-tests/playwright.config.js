import { defineConfig, devices } from '@playwright/test'

// The suite runs against a real `factory` built with the web UI
// (`cargo build -p factory-cli --features web-ui`); each test starts its own
// server from it (helpers/factory.js). Without it nothing can run, and
// skipping would leave a green suite that tested nothing.
if (!process.env.FACTORY_BIN) {
  throw new Error(
    'the end-to-end tests need FACTORY_BIN: the path of a `factory` built with `--features web-ui` ' +
      '(scripts/run-tests.sh --e2e builds it and sets it)',
  )
}

export default defineConfig({
  testDir: './tests',
  // Every test has a factory, a repository and a server of its own.
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  // A task's whole way, from the backlog to a published pull request, is a
  // few agent sessions of a second or so each.
  timeout: 90_000,
  expect: { timeout: 20_000 },
  reporter: [['list']],
  outputDir: './test-results',
  use: {
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
    actionTimeout: 15_000,
    navigationTimeout: 15_000,
  },
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
})
