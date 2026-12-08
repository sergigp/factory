import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it } from "vitest";
import { readSettings, saveSettings, type Surroundings } from "../api/settings";
import { startNewFake, TEST_NOW } from "../test-support/fake-board";
import { fakeClock } from "../test-support/fake-clock";
import { renderInApp } from "../test-support/render-in-app";
import { SettingsDialog } from "./SettingsDialog";

/** The dialog reads nothing of the factory: it opens on an empty board. */
beforeEach(() => {
  startNewFake({ projects: [], clock: fakeClock(TEST_NOW) });
});

it("should show the default server if none is saved", () => {
  renderInApp(<SettingsDialog onClose={() => undefined} />);

  expect(fields()).toEqual({
    server: "",
    ssh: "",
    serverPlaceholder: "http://127.0.0.1:7777",
  });
});

it("should show the settings saved", () => {
  saveSettings({ serverAddress: "lab:7777", sshHost: "lab" });

  renderInApp(<SettingsDialog onClose={() => undefined} />);

  expect(fields()).toEqual({
    server: "lab:7777",
    ssh: "lab",
    serverPlaceholder: "http://127.0.0.1:7777",
  });
});

it("should save the settings", async () => {
  const user = userEvent.setup();
  renderInApp(<SettingsDialog onClose={() => undefined} />);

  await user.type(screen.getByLabelText("Factory server"), "lab:7777");
  await user.type(
    screen.getByLabelText("SSH host of the server's machine (optional)"),
    "me@lab",
  );
  await user.click(screen.getByRole("button", { name: "Save and reload" }));

  expect(readSettings()).toEqual({
    serverAddress: "lab:7777",
    sshHost: "me@lab",
  });
});

it("should save an emptied setting as the default", async () => {
  saveSettings({ serverAddress: "lab:7777", sshHost: "lab" });
  const user = userEvent.setup();
  renderInApp(<SettingsDialog onClose={() => undefined} />);

  await user.clear(
    screen.getByLabelText("SSH host of the server's machine (optional)"),
  );
  await user.click(screen.getByRole("button", { name: "Save and reload" }));

  expect(readSettings()).toEqual({ serverAddress: "lab:7777", sshHost: undefined });
});

it("should close without saving", async () => {
  const closed: string[] = [];
  const user = userEvent.setup();
  renderInApp(<SettingsDialog onClose={() => closed.push("closed")} />);

  await user.type(screen.getByLabelText("Factory server"), "lab:7777");
  await user.click(screen.getByRole("button", { name: "Cancel" }));

  expect([closed, readSettings()]).toEqual([
    ["closed"],
    { serverAddress: undefined, sshHost: undefined },
  ]);
});

it("should not ask for the server on a page the server serves", () => {
  renderInApp(
    <SettingsDialog onClose={() => undefined} where={servedByLab()} />,
  );

  expect([
    screen.queryByLabelText("Factory server"),
    screen.getByText("http://lab:7777"),
  ]).toEqual([null, expect.anything()]);
});

it("should keep the SSH host on a page the server serves", async () => {
  const user = userEvent.setup();
  renderInApp(
    <SettingsDialog onClose={() => undefined} where={servedByLab()} />,
  );

  await user.type(
    screen.getByLabelText("SSH host of the server's machine (optional)"),
    "lab",
  );
  await user.click(screen.getByRole("button", { name: "Save and reload" }));

  expect(readSettings()).toEqual({ serverAddress: undefined, sshHost: "lab" });
});

function servedByLab(): Surroundings {
  return { named: undefined, tauri: false, dev: false, origin: "http://lab:7777" };
}

function fields() {
  const server = screen.getByLabelText<HTMLInputElement>("Factory server");
  const ssh = screen.getByLabelText<HTMLInputElement>(
    "SSH host of the server's machine (optional)",
  );
  return {
    server: server.value,
    ssh: ssh.value,
    serverPlaceholder: server.placeholder,
  };
}
