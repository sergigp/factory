import { useState } from "react";
import { defaultServerAddress, readSettings, saveSettings } from "../api/settings";
import { Dialog } from "./Dialog";

/** What the app keeps on this machine: where the factory server is, and
 * how to reach its machine over SSH. Saving starts the app again, on the
 * server it now names. */
export function SettingsDialog({ onClose }: { onClose(): void }) {
  const [saved] = useState(readSettings);
  const [serverAddress, setServerAddress] = useState(saved.serverAddress ?? "");
  const [sshHost, setSshHost] = useState(saved.sshHost ?? "");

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
          <button type="button" className="link" onClick={onClose}>
            Cancel
          </button>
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
        <div className="field">
          <label htmlFor="settings-server" className="strong">
            Factory server
          </label>
          <input
            id="settings-server"
            className="input mono"
            autoFocus
            placeholder={defaultServerAddress()}
            value={serverAddress}
            onChange={(event) => setServerAddress(event.target.value)}
          />
          <p className="small muted">
            The address <code>factory serve</code> listens on, as <code>lab:7777</code> or <code>https://…</code>. Leave it empty for the default.
          </p>
        </div>
        <div className="field">
          <label htmlFor="settings-ssh" className="strong">
            SSH host of the server's machine (optional)
          </label>
          <input
            id="settings-ssh"
            className="input mono"
            placeholder="lab"
            value={sshHost}
            onChange={(event) => setSshHost(event.target.value)}
          />
          <p className="small muted">
            As <code>ssh &lt;host&gt;</code> reaches it. With it, a worktree opens in VS Code over SSH; without it, as a
            folder of this machine.
          </p>
        </div>
      </form>
    </Dialog>
  );
}
