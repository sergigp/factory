import { useState } from "react";
import {
  defaultServerAddress,
  readSettings,
  saveSettings,
  servedByServer,
  surroundings,
  type Surroundings,
} from "../api/settings";
import { Dialog } from "./Dialog";
import { TextLink } from "../ui/TextLink";

/** What the app keeps on this machine: where the factory server is, and
 * how to reach its machine over SSH. Saving starts the app again, on the
 * server it now names. A page the server serves asks only for the SSH host:
 * it talks to the server it came from. */
export function SettingsDialog({
  onClose,
  where = surroundings(),
}: {
  onClose: () => void;
  where?: Surroundings;
}) {
  const [saved] = useState(readSettings);
  const [serverAddress, setServerAddress] = useState(saved.serverAddress ?? "");
  const [sshHost, setSshHost] = useState(saved.sshHost ?? "");
  const asksForServer = !servedByServer(where);
  const server = defaultServerAddress(where);

  const save = () => {
    saveSettings({ serverAddress, sshHost });
    window.location.reload();
  };

  return (
    <Dialog
      title="Settings"
      subtitle="Kept on this machine"
      onClose={onClose}
      footer={
        <>
          <TextLink onClick={onClose}>
            Cancel
          </TextLink>
          <span className="grow" />
          <button type="submit" form="settings" className="button primary">
            Save and reload
          </button>
        </>
      }
    >
      <form
        id="settings"
        className="stack"
        onSubmit={(event) => {
          event.preventDefault();
          save();
        }}
      >
        {asksForServer ? (
          <div className="field">
            <label htmlFor="settings-server" className="strong">
              Factory server
            </label>
            <input
              id="settings-server"
              className="input mono"
              autoFocus
              placeholder={server}
              value={serverAddress}
              onChange={(event) => setServerAddress(event.target.value)}
            />
            <p className="small muted">
              Where the tasks are kept and the agents run. This app carries its
              own copy of the board and reads and changes everything through
              that server, so it has to know where it is: the address{" "}
              <code>factory serve</code> listens on, as the machine's tailnet
              address <code>100.64.0.1:7777</code> or <code>https://…</code>. A
              name such as <code>lab:7777</code> works once the server lists it
              in <code>allowed_hosts</code>. Leave it empty for{" "}
              <code>{server}</code>.
            </p>
          </div>
        ) : (
          <p className="small muted">
            This page comes from the factory server at <code>{server}</code> and
            talks to it: there is no server to set.
          </p>
        )}
        <div className="field">
          <label htmlFor="settings-ssh" className="strong">
            SSH host of the server's machine (optional)
          </label>
          <input
            id="settings-ssh"
            className="input mono"
            autoFocus={!asksForServer}
            placeholder="lab"
            value={sshHost}
            onChange={(event) => setSshHost(event.target.value)}
          />
          <p className="small muted">
            Only for opening a task's worktree in VS Code. The worktrees are on
            the server's machine, not on this one, so VS Code reaches them over
            SSH: write the host as <code>ssh &lt;host&gt;</code> reaches it, as{" "}
            <code>lab</code> or <code>me@lab</code>. Leave it empty if the
            server runs on this machine: the worktree then opens as a folder
            here.
          </p>
        </div>
      </form>
    </Dialog>
  );
}
