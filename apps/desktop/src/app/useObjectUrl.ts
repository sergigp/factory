import { useEffect, useState } from "react";

/** A URL the page can show `blob` at, made once the component is on the
 * page and given back when it goes or the blob changes; undefined until
 * then, and while there is no blob. */
export function useObjectUrl(blob: Blob | undefined): string | undefined {
  const [made, setMade] = useState<{ blob: Blob; url: string }>();

  useEffect(() => {
    if (!blob) {
      return;
    }
    let live = true;
    let url: string | undefined;
    // Made after the effect, so a mount React undoes at once (StrictMode)
    // gives nothing back that the page still shows.
    void Promise.resolve().then(() => {
      if (live) {
        url = URL.createObjectURL(blob);
        setMade({ blob, url });
      }
    });
    return () => {
      live = false;
      if (url) {
        URL.revokeObjectURL(url);
      }
    };
  }, [blob]);

  return made !== undefined && made.blob === blob ? made.url : undefined;
}
