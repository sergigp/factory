import { useEffect, useRef, type ReactNode } from "react";
import { Messages } from "../app/Messages";

interface Props {
  title: string;
  subtitle?: string;
  onClose: () => void;
  children: ReactNode;
  footer?: ReactNode;
  /** As wide as the window allows, for what does not fit the usual width. */
  wide?: boolean;
  /** Focus the dialog itself on open (tabIndex -1, no outline), for dialogs with no field to type in. */
  focusSelf?: boolean;
}

/** A modal over the app. Escape and a click outside close it. */
export function Dialog({ title, subtitle, onClose, children, footer, wide = false, focusSelf = false }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const element = dialog.current;
    if (element && !element.open) {
      element.showModal();
      if (focusSelf) {
        element.focus();
      }
    }
  }, [focusSelf]);

  return (
    <dialog
      ref={dialog}
      className={wide ? "dialog wide" : "dialog"}
      aria-label={title}
      tabIndex={focusSelf ? -1 : undefined}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      onMouseDown={(event) => event.target === dialog.current && onClose()}
    >
      <div className="dialog-box">
        <div className="dialog-head">
          <h1>{title}</h1>
          {subtitle && <p className="muted">{subtitle}</p>}
        </div>
        <Messages />
        <div className="dialog-body">{children}</div>
        {footer && <div className="dialog-foot">{footer}</div>}
      </div>
    </dialog>
  );
}
