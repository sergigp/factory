/** Runs `work` when asked, never twice at once: asked again while it runs,
 * it runs once more when that run is over, however often it was asked. So
 * a burst of events costs two loads, and an older answer never lands after
 * a newer one. */
export function coalesced(work: () => Promise<unknown>): () => void {
  let running = false;
  let askedAgain = false;

  const run = () => {
    if (running) {
      askedAgain = true;
      return;
    }
    running = true;
    const done = () => {
      running = false;
      if (askedAgain) {
        askedAgain = false;
        run();
      }
    };
    work().then(done, done);
  };
  return run;
}
