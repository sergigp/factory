import { useApp } from "../app/app-context";
import { GitHubMark } from "../ui/GitHubMark";
import { pullRequestNumber } from "./needs-you";
import { openingOutside } from "./opening-outside";

/** "PR #53 ↗", a link that opens the pull request outside the app; nothing for a task with no pull request. */
export function PullRequestLink({ url }: { url: string | null }) {
  const app = useApp();
  if (url === null) {
    return null;
  }
  const number = pullRequestNumber(url);
  return (
    <a
      className="link"
      href={url}
      onClick={openingOutside(app, url)}
    >
      <GitHubMark />
      {number === undefined ? "PR ↗" : `PR #${number} ↗`}
    </a>
  );
}
