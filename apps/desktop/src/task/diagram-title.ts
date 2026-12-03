const FRONTMATTER = /^---[ \t]*\r?\n([\s\S]*?)\r?\n---[ \t]*(\r?\n|$)/;
const TITLE = /^title:[ \t]*(.+?)[ \t]*$/m;

/** The `title` of a diagram's frontmatter, if any. */
export function diagramTitle(source: string): string | undefined {
  const title = FRONTMATTER.exec(source.trimStart())?.[1]?.match(TITLE)?.[1];
  return title ? unquoted(title) : undefined;
}

function unquoted(text: string): string {
  return /^(["']).*\1$/.test(text) ? text.slice(1, -1) : text;
}
