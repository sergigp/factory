// The types of factory.js, for the desktop app's contract suite, which
// starts a factory with it (apps/desktop/src/api/http-factory.contract.test.ts).

export interface FactoryPaths {
  root: string
  home: string
  repository: string
  state: string
  user: string
}

export interface Factory {
  readonly url: string
  readonly project: string
  readonly paths: FactoryPaths
  commitOnMain(path: string, content: string): void
  cli(...args: string[]): string
  cliIn(cwd: string, args: string[]): string
  logs(): { server: string; agent: string }
  stop(options?: { keep?: boolean }): Promise<void>
}

export function startFactory(): Promise<Factory>
