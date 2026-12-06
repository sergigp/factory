import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";

export const AUTOSAVE_AFTER_MS = 2_000;

export interface Autosave {
  readonly text: string;
  readonly state: "saved" | "saving" | "unsaved";
  type(text: string): void;
  /** Saves now if the text differs from `saved` and is not blank; resolves whether nothing is left unsaved. */
  flush(): Promise<boolean>;
}

/** Text being edited, saved through `save` `AUTOSAVE_AFTER_MS` after the last `type` and on unmount. */
export function useAutosave(saved: string, save: (text: string) => Promise<boolean>): Autosave {
  const [draft, setDraft] = useState<string>();
  const [saving, setSaving] = useState(false);
  /** What was last saved here, until `saved` says it too. */
  const [confirmed, setConfirmed] = useState<{ over: string; text: string }>();
  const [seen, setSeen] = useState(saved);
  const baseline = confirmed?.over === saved ? confirmed.text : saved;
  if (seen !== saved) {
    setSeen(saved);
    const before = confirmed?.over === seen ? confirmed.text : seen;
    if (draft !== undefined && draft.trim() === before.trim() && draft.trim() !== saved.trim()) {
      setDraft(undefined);
    }
  }

  const latest = useRef({ draft, baseline, saved, save });
  useLayoutEffect(() => {
    latest.current = { ...latest.current, baseline, saved, save };
  });
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const inFlight = useRef<Promise<boolean>>(undefined);

  const flush = useCallback(async (): Promise<boolean> => {
    clearTimeout(timer.current);
    if (inFlight.current !== undefined && !(await inFlight.current)) {
      return false;
    }
    const { draft: text, baseline: stored, saved: over, save: send } = latest.current;
    if (text === undefined || text.trim() === stored.trim()) {
      return true;
    }
    if (text.trim() === "") {
      return false;
    }
    setSaving(true);
    const sending = send(text);
    inFlight.current = sending;
    const went = await sending;
    inFlight.current = undefined;
    setSaving(false);
    if (went) {
      latest.current.baseline = text;
      setConfirmed({ over, text });
    }
    return went && latest.current.draft === text;
  }, []);

  const type = useCallback(
    (text: string) => {
      latest.current.draft = text;
      setDraft(text);
      clearTimeout(timer.current);
      timer.current = setTimeout(() => void flush(), AUTOSAVE_AFTER_MS);
    },
    [flush],
  );

  useEffect(
    () => () => {
      void flush();
    },
    [flush],
  );

  const dirty = draft !== undefined && draft.trim() !== baseline.trim();
  return { text: draft ?? saved, state: saving ? "saving" : dirty ? "unsaved" : "saved", type, flush };
}
