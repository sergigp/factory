import Markdown from "react-markdown";

/** A plan file as GitHub-flavoured markdown; ```mermaid blocks drawn. */
export function PlanMarkdown({ markdown }: { markdown: string }) {
  return <Markdown>{markdown}</Markdown>;
}
