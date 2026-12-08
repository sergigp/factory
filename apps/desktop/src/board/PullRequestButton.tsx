import { useApp } from "../app/app-context";
import { GitHubMark } from "../ui/GitHubMark";
import { openingOutside } from "./opening-outside";

/** The pull request as a button-look link, without its number; nothing for a task with no pull request. */
export function PullRequestButton({ url, size }: { url: string | undefined; size: "row" | "card" }) {
  const app = useApp();
  if (url === undefined) {
    return null;
  }
  return (
    <a className={`button pr-button${size === "row" ? " row-size" : ""}`} href={url} title="Open the pull request on GitHub" onClick={openingOutside(app, url)}>
      <GitHubMark size={14} />
      {size === "card" ? "Open PR ↗" : "PR ↗"}
    </a>
  );
}
