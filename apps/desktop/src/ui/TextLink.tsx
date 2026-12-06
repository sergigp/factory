import type { ButtonHTMLAttributes } from "react";

type TextLinkProps = Omit<ButtonHTMLAttributes<HTMLButtonElement>, "type" | "className"> & {
  /** Failure red, for a link that cancels or removes. */
  readonly tone?: "danger";
};

/** An in-app text link: a button with the one link look. */
export function TextLink({ tone, ...props }: TextLinkProps) {
  return <button {...props} type="button" className={tone === "danger" ? "link danger" : "link"} />;
}
