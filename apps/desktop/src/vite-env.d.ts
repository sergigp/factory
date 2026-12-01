/// <reference types="vite/client" />

interface ImportMetaEnv {
  /** `fake` runs the app on sample data in memory, with no server. */
  readonly VITE_FACTORY?: string;
  /** The factory server the app talks to when its settings name none. */
  readonly VITE_FACTORY_SERVER?: string;
}
