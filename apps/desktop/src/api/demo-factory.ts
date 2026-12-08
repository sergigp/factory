import { systemClock } from "./clock";
import { createFakeFactory, type FakeDelays, type FakeFactory } from "./fake-factory";
import { seedProjects } from "./fake-seed";

/** How long the demo's fake takes: long enough for loading states to be
 * seen and agents to be watched at work. */
const DEMO_DELAYS: FakeDelays = { answer: 150, checks: 1500, line: 40, agent: 6000, merge: 15_000, check: 5000 };

/** The fake factory of demo mode (`VITE_FACTORY=fake`): the sample board, on
 * the machine's clock, at a human pace. */
export function createDemoFactory(): FakeFactory {
  return createFakeFactory({ projects: seedProjects(systemClock.now()), clock: systemClock, delays: DEMO_DELAYS });
}
