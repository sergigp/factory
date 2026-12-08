import type { FakeProject } from "../api/fake-project";
import type { FakeTask } from "../api/fake-task";

/** The project `todo-cli` of the fake factory, holding `tasks`; `overrides` say what differs. */
export function aFakeProject(tasks: FakeTask[] = [], overrides: Partial<FakeProject> = {}): FakeProject {
  return { name: "todo-cli", repository: "~/dev/personal/todo-cli", tasks, ...overrides };
}
