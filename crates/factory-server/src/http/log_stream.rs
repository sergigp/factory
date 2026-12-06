//! A session's log as a stream of its lines, which goes on for as long as
//! the session runs.

use std::convert::Infallible;
use std::io::SeekFrom;
use std::path::PathBuf;
use std::time::Duration;

use axum::response::sse::{Event as SseEvent, KeepAlive, KeepAliveStream, Sse};
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio::sync::mpsc::{self, Sender};
use tokio_stream::wrappers::ReceiverStream;

use crate::scheduler::{Scheduler, TaskKey};

/// How often a log that is being written is read again.
const POLL: Duration = Duration::from_millis(250);
/// The name of the event that says the log is over.
const END: &str = "end";
/// How many lines may wait for a slow listener before the log is read
/// again.
const BACKLOG: usize = 256;

/// A log as Server-Sent Events: one per line, whose data is the line, and
/// a last one named `end`, whose data is `end` (a browser dispatches no
/// event with empty data), when the session that wrote it is over.
pub type LogLines = Sse<KeepAliveStream<ReceiverStream<Result<SseEvent, Infallible>>>>;

/// Where the lines of a log come from.
pub enum LogSource {
    /// The file a session at work on the task is writing.
    Live { task: TaskKey, log: PathBuf },
    /// What a session that is over printed.
    Ended(String),
}

/// The lines of the log, from its first one, or only its last `tail` lines
/// first.
pub fn lines(scheduler: Scheduler, source: LogSource, tail: Option<usize>) -> LogLines {
    let (lines, listener) = mpsc::channel(BACKLOG);
    tokio::spawn(async move {
        match source {
            LogSource::Live { task, log } => {
                let session = log.clone();
                let writing = move || scheduler.session_log(&task).as_ref() == Some(&session);
                follow(writing, log, tail, &lines).await
            }
            LogSource::Ended(content) => {
                let all = content.lines().map(String::from).collect();
                let _ = send_all(&lines, last(all, tail)).await;
            }
        }
        let _ = lines
            .send(Ok(SseEvent::default().event(END).data(END)))
            .await;
    });
    Sse::new(ReceiverStream::new(listener)).keep_alive(KeepAlive::default())
}

/// Sends what the session writes for as long as `writing` says it does
/// and somebody listens: a listener that goes is noticed at once, also
/// while the session writes nothing. A last read after the session ended
/// takes what it wrote at the very end.
async fn follow(
    writing: impl Fn() -> bool,
    log: PathBuf,
    tail: Option<usize>,
    lines: &Sender<Result<SseEvent, Infallible>>,
) {
    let mut file = Tail::new(log);
    let mut first = true;
    let mut ticks = tokio::time::interval(POLL);
    loop {
        tokio::select! {
            () = lines.closed() => return,
            _ = ticks.tick() => {}
        }
        let still_writing = writing();
        let read = file.read().await;
        // Only the first read holds what was written before the follower
        // came: it is the one a tail cuts.
        let read = if std::mem::take(&mut first) {
            last(read, tail)
        } else {
            read
        };
        if send_all(lines, read).await.is_err() {
            return;
        }
        if !still_writing {
            let _ = send_all(lines, file.rest()).await;
            return;
        }
    }
}

/// The last `tail` of `lines`, or all of them without a tail.
fn last(lines: Vec<String>, tail: Option<usize>) -> Vec<String> {
    match tail {
        Some(tail) => {
            let skipped = lines.len().saturating_sub(tail);
            lines.into_iter().skip(skipped).collect()
        }
        None => lines,
    }
}

/// Fails once nobody listens.
async fn send_all(
    lines: &Sender<Result<SseEvent, Infallible>>,
    read: Vec<String>,
) -> Result<(), ()> {
    for line in read {
        // A carriage return would end the event's data: the line goes
        // without it.
        let line = SseEvent::default().data(line.replace('\r', ""));
        lines.send(Ok(line)).await.map_err(|_| ())?;
    }
    Ok(())
}

/// Reads a file that grows, a whole line at a time.
struct Tail {
    file: PathBuf,
    /// How much of the file was read.
    read: u64,
    /// The start of a line whose end is not written yet.
    partial: Vec<u8>,
}

impl Tail {
    fn new(file: PathBuf) -> Self {
        Self {
            file,
            read: 0,
            partial: vec![],
        }
    }

    /// The lines written since the last read. A file that is not there
    /// yet, or cannot be read now, has none.
    async fn read(&mut self) -> Vec<String> {
        let written = self.written().await.unwrap_or_default();
        self.read += written.len() as u64;
        self.partial.extend(written);
        let Some(end) = self.partial.iter().rposition(|byte| *byte == b'\n') else {
            return vec![];
        };
        let whole: Vec<u8> = self.partial.drain(..=end).collect();
        String::from_utf8_lossy(&whole[..end])
            .lines()
            .map(String::from)
            .collect()
    }

    /// The last line, if the file does not end with a line break.
    fn rest(&mut self) -> Vec<String> {
        let rest = std::mem::take(&mut self.partial);
        if rest.is_empty() {
            vec![]
        } else {
            vec![String::from_utf8_lossy(&rest).into_owned()]
        }
    }

    async fn written(&self) -> std::io::Result<Vec<u8>> {
        let mut file = File::open(&self.file).await?;
        file.seek(SeekFrom::Start(self.read)).await?;
        let mut written = vec![];
        file.read_to_end(&mut written).await?;
        Ok(written)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::LONG;

    #[test]
    fn it_should_stop_following_a_silent_session_once_nobody_listens() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("session.jsonl");
        let (lines, listener) = mpsc::channel(BACKLOG);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();

        let stopped = runtime.block_on(async {
            let following = tokio::spawn(async move { follow(|| true, log, None, &lines).await });
            drop(listener);
            tokio::time::timeout(LONG, following).await
        });

        assert!(matches!(stopped, Ok(Ok(()))));
    }
}
