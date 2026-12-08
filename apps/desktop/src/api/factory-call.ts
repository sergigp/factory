import type { Factory } from "./factory";

/** What the app can ask of a factory, but hearing what changed. */
export type Verb = Exclude<keyof Factory, "onChange">;

/** One call a factory received: the verb and the arguments it was given. */
export type FactoryCall = { [V in Verb]: { verb: V; args: Parameters<Factory[V]> } }[Verb];

/** The verbs that ask the factory to change something; the others only read. */
export const WRITES: readonly Verb[] = [
  "add",
  "edit",
  "plan",
  "build",
  "feedback",
  "answer",
  "close",
  "cancel",
  "remove",
  "attach",
  "detach",
  "run",
  "moveInQueue",
  "setRoute",
  "approve",
];
