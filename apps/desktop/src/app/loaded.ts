/** A read that is on its way, failed with a message, or answered with a value. */
export type Loaded<T> = { status: "loading" } | { status: "failed"; message: string } | { status: "loaded"; value: T };
