/** Text whose `backquoted` parts are shown as code; a backquote left open stays as it is. */
export function InlineCode({ text }: { text: string }) {
  const parts = text.split("`");
  const closed = parts.length % 2 === 1 ? parts : [...parts.slice(0, -2), `${parts.at(-2) ?? ""}\`${parts.at(-1) ?? ""}`];
  return <>{closed.map((part, index) => (index % 2 === 1 ? <code key={index} className="inline-code">{part}</code> : part))}</>;
}
