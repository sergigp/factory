import { expect, it } from "vitest";
import {
  defaultServerAddress,
  effectiveSettings,
  readSettings,
  servedByServer,
  saveSettings,
  serverAddress,
  type SettingsStorage,
  type Surroundings,
} from "./settings";

it("should have no server address and no host until some are saved", () => {
  expect(readSettings(storage())).toEqual({
    serverAddress: undefined,
    sshHost: undefined,
  });
});

it("should keep what is saved", () => {
  const kept = storage();

  saveSettings({ serverAddress: " http://lab:7777 ", sshHost: "lab" }, kept);

  expect(readSettings(kept)).toEqual({
    serverAddress: "http://lab:7777",
    sshHost: "lab",
  });
});

it("should go back to the default if a field is saved empty", () => {
  const kept = storage();
  saveSettings({ serverAddress: "http://lab:7777", sshHost: "lab" }, kept);

  saveSettings({ serverAddress: "", sshHost: " " }, kept);

  expect(readSettings(kept)).toEqual({ serverAddress: undefined, sshHost: undefined });
});

it("should ignore what it cannot read", () => {
  const kept = storage();
  kept.setItem("factory.settings", "not json");

  expect(readSettings(kept)).toEqual({ serverAddress: undefined, sshHost: undefined });
});

it("should talk to the server the settings name", () => {
  expect(
    serverAddress(
      { serverAddress: "http://lab:7777/", sshHost: undefined },
      "http://127.0.0.1:7777",
    ),
  ).toEqual("http://lab:7777");
});

it("should talk to the default server if the settings name none", () => {
  expect(
    serverAddress(
      { serverAddress: undefined, sshHost: undefined },
      "http://127.0.0.1:7777",
    ),
  ).toEqual("http://127.0.0.1:7777");
});

it("should take an address without a scheme as http", () => {
  const addresses = [
    "lab:7777",
    "localhost:7777",
    "127.0.0.1:7777/",
    "https://lab.example.ts.net",
  ].map((address) =>
    serverAddress(
      { serverAddress: address, sshHost: undefined },
      "http://127.0.0.1:7777",
    ),
  );

  expect(addresses).toEqual([
    "http://lab:7777",
    "http://localhost:7777",
    "http://127.0.0.1:7777",
    "https://lab.example.ts.net",
  ]);
});

it("should default to the server that served the page", () => {
  expect(
    defaultServerAddress({ ...inBrowser(), origin: "http://lab:7777" }),
  ).toEqual("http://lab:7777");
});

it("should default to the server of this machine in the desktop app's window", () => {
  expect(
    defaultServerAddress({
      ...inBrowser(),
      tauri: true,
      origin: "tauri://localhost",
    }),
  ).toEqual("http://127.0.0.1:7777");
});

it("should default to the server of this machine under the development server", () => {
  expect(
    defaultServerAddress({
      ...inBrowser(),
      dev: true,
      origin: "http://localhost:1420",
    }),
  ).toEqual("http://127.0.0.1:7777");
});

it("should default to the server the build names", () => {
  expect(
    defaultServerAddress({
      ...inBrowser(),
      tauri: true,
      named: "http://lab:7777",
    }),
  ).toEqual("http://lab:7777");
});

it("should be served by the server only in a browser that got the page from it", () => {
  const places = [
    inBrowser(),
    { ...inBrowser(), tauri: true, origin: "tauri://localhost" },
    { ...inBrowser(), dev: true, origin: "http://localhost:1420" },
    { ...inBrowser(), named: "http://lab:7777" },
    { ...inBrowser(), origin: undefined },
  ].map((where) => servedByServer(where));

  expect(places).toEqual([true, false, false, false, false]);
});

it("should ignore a saved server on a page the server serves", () => {
  expect(
    effectiveSettings(
      { serverAddress: "http://elsewhere:7777", sshHost: "lab" },
      inBrowser(),
    ),
  ).toEqual({ serverAddress: undefined, sshHost: "lab" });
});

it("should keep a saved server in the desktop app's window", () => {
  const settings = { serverAddress: "http://lab:7777", sshHost: "lab" };

  expect(
    effectiveSettings(settings, {
      ...inBrowser(),
      tauri: true,
      origin: "tauri://localhost",
    }),
  ).toEqual(settings);
});

function inBrowser(): Surroundings {
  return { named: undefined, tauri: false, dev: false, origin: "http://lab:7777" };
}

function storage(): SettingsStorage {
  const kept = new Map<string, string>();
  return {
    getItem: (key) => kept.get(key) ?? null,
    setItem: (key, value) => {
      kept.set(key, value);
    },
  };
}
