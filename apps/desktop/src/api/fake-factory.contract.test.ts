import { describeFactoryContract } from "./factory-contract";
import { createFakeFactory } from "./fake-factory";
import { fakeClock } from "../test-support/fake-clock";

describeFactoryContract("the fake factory", () =>
  Promise.resolve({
    factory: createFakeFactory({
      projects: [{ name: "todo-cli", repository: "/home/lab/todo-cli", tasks: [] }],
      clock: fakeClock(new Date("2026-12-01T10:00:00Z")),
      paused: true,
    }),
    project: "todo-cli",
    home: "~/.factory",
    repository: "/home/lab/todo-cli",
    stop: () => Promise.resolve(),
  }),
);
