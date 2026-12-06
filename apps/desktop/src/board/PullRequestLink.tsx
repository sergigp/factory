import { useApp } from "../app/app-context";
import { openOutside } from "../app/open-outside";
import { messageOf } from "../app/useBoard";
import { pullRequestNumber } from "./needs-you";

/** "PR #53 ↗", a link that opens the pull request outside the app; nothing for a task with no pull request. */
export function PullRequestLink({ url }: { url: string | null }) {
  const app = useApp();
  if (url === null) {
    return null;
  }
  const number = pullRequestNumber(url);
  return (
    <a
      className="pr-link"
      href={url}
      onClick={(event) => {
        event.preventDefault();
        openOutside(url).catch((error) => app.notify(messageOf(error)));
      }}
    >
      {number === undefined ? "PR ↗" : `PR #${number} ↗`}
    </a>
  );
}
