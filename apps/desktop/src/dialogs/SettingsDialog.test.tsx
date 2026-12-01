import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { readSettings, saveSettings } from "../api/settings";
import { renderInApp } from "../test-support/render-in-app";
import { SettingsDialog } from "./SettingsDialog";

it("should show the default server if none is saved", () => {
  renderInApp(<SettingsDialog onClose={() => undefined} />);

  expect(fields()).toEqual({ server: "", ssh: "", serverPlaceholder: "http://127.0.0.1:7777" });
});

it("should show the settings saved", () => {
  saveSettings({ serverAddress: "lab:7777", sshHost: "lab" });

  renderInApp(<SettingsDialog onClose={() => undefined} />);

  expect(fields()).toEqual({ server: "lab:7777", ssh: "lab", serverPlaceholder: "http://127.0.0.1:7777" });
});

it("should save the settings", async () => {
  const user = userEvent.setup();
  renderInApp(<SettingsDialog onClose={() => undefined} />);

  await user.type(screen.getByLabelText("Factory server"), "lab:7777");
  await user.type(screen.getByLabelText("SSH host of the server's machine (optional)"), "me@lab");
  await user.click(screen.getByRole("button", { name: "Save and reload" }));

  expect(readSettings()).toEqual({ serverAddress: "lab:7777", sshHost: "me@lab" });
});

it("should save an emptied setting as the default", async () => {
  saveSettings({ serverAddress: "lab:7777", sshHost: "lab" });
  const user = userEvent.setup();
  renderInApp(<SettingsDialog onClose={() => undefined} />);

  await user.clear(screen.getByLabelText("SSH host of the server's machine (optional)"));
  await user.click(screen.getByRole("button", { name: "Save and reload" }));

  expect(readSettings()).toEqual({ serverAddress: "lab:7777", sshHost: null });
});

it("should close without saving", async () => {
  const closed: string[] = [];
  const user = userEvent.setup();
  renderInApp(<SettingsDialog onClose={() => closed.push("closed")} />);

  await user.type(screen.getByLabelText("Factory server"), "lab:7777");
  await user.click(screen.getByRole("button", { name: "Cancel" }));

  expect([closed, readSettings()]).toEqual([["closed"], { serverAddress: null, sshHost: null }]);
});

function fields() {
  const server = screen.getByLabelText<HTMLInputElement>("Factory server");
  const ssh = screen.getByLabelText<HTMLInputElement>("SSH host of the server's machine (optional)");
  return { server: server.value, ssh: ssh.value, serverPlaceholder: server.placeholder };
}
