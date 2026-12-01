import type { Factory } from "./factory";
import { createFakeFactory } from "./fake-factory";

/** The factory the whole app talks to. The one place to swap the fake for
 * the real one. */
export const factory: Factory = createFakeFactory();
