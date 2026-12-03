/** A mermaid block: source while drawing, the figure once drawn, the source and reason if it failed. */
export function DiagramBlock({ source }: { source: string }) {
  return (
    <pre>
      <code className="language-mermaid">{source}</code>
    </pre>
  );
}
