import type { Comment, Readiness } from "./factory";
import type { FakeTask } from "./fake-task";

/** A project of the fake factory, with what it holds. */
export interface FakeProject {
  name: string;
  repository: string;
  tasks: FakeTask[];
  /** What its setup misses; ready when not given. */
  readiness?: Readiness;
  /** The review comments of its tasks' pull requests, by task slug. */
  comments?: Readonly<Record<string, readonly Comment[]>>;
}
