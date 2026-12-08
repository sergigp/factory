// @vitest-environment node
import { describe } from "vitest";
import { startFactory } from "../../../../e2e-tests/helpers/factory.js";
import { describeFactoryContract } from "./factory-contract";
import { createHttpFactory } from "./http-factory";

/** The `factory` binary to run; the suite is skipped without one
 * (`scripts/run-tests.sh --e2e` builds it and sets it). */
const FACTORY_BIN = import.meta.env.FACTORY_BIN as string | undefined;

describe.skipIf(FACTORY_BIN === undefined)("the factory server", () => {
  describeFactoryContract("the HTTP factory", async () => {
    const server = await startFactory();
    try {
      server.cliIn(server.paths.repository, ["scheduler", "pause"]);
    } catch (error) {
      await server.stop();
      throw error;
    }
    return {
      factory: createHttpFactory(server.url, fetch, { subscribe: () => () => {} }),
      project: server.project,
      home: server.paths.home,
      repository: server.paths.repository,
      stop: () => server.stop(),
    };
  });
});
