//! Follows a log file while the game writes it: polls its size and sends only
//! the lines written since, never the whole file again.

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use serde::Serialize;

/// How often the file's size is checked.
const POLL: Duration = Duration::from_millis(300);
/// The most one tick reads, so a burst of output arrives in several events.
const MAX_CHUNK: u64 = 4 * 1024 * 1024;

/// What a watch sends to the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "kind")]
pub enum LogEvent {
    /// Whole lines written since the last event.
    Append { text: String },
    /// The file is shorter than what was already sent (the game started a new
    /// log): the UI reads it again. The watch ends.
    Reset,
}

/// What one look at the file found.
#[derive(Debug, PartialEq, Eq)]
enum Poll {
    Idle,
    Reset,
    /// New complete lines, and where the file is read from next.
    Lines {
        text: String,
        next: u64,
    },
}

/// Watches `path` from byte `offset` until `cancel` is set, the file starts
/// over, or `emit` returns `false` (nobody is listening any more).
pub fn watch(
    path: &Path,
    mut offset: u64,
    cancel: &AtomicBool,
    emit: &mut dyn FnMut(LogEvent) -> bool,
) {
    while !cancel.load(Ordering::SeqCst) {
        thread::sleep(POLL);
        match poll(path, offset) {
            Poll::Idle => {}
            Poll::Reset => {
                emit(LogEvent::Reset);
                return;
            }
            Poll::Lines { text, next } => {
                offset = next;
                if !emit(LogEvent::Append { text }) {
                    return;
                }
            }
        }
    }
}

fn poll(path: &Path, offset: u64) -> Poll {
    let Ok(size) = fs::metadata(path).map(|meta| meta.len()) else {
        return Poll::Idle;
    };
    match size.cmp(&offset) {
        std::cmp::Ordering::Less => Poll::Reset,
        std::cmp::Ordering::Equal => Poll::Idle,
        std::cmp::Ordering::Greater => {
            read_lines(path, offset, size - offset).unwrap_or(Poll::Idle)
        }
    }
}

/// The complete lines in the `available` bytes from `offset` (at most
/// [`MAX_CHUNK`]). A line still being written waits for its newline, unless
/// the chunk is full without one.
fn read_lines(path: &Path, offset: u64, available: u64) -> std::io::Result<Poll> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut bytes = Vec::new();
    file.take(available.min(MAX_CHUNK))
        .read_to_end(&mut bytes)?;
    let end = match bytes.iter().rposition(|byte| *byte == b'\n') {
        Some(newline) => newline + 1,
        None if bytes.len() as u64 >= MAX_CHUNK => bytes.len(),
        None => return Ok(Poll::Idle),
    };
    Ok(Poll::Lines {
        text: String::from_utf8_lossy(&bytes[..end]).into_owned(),
        next: offset + end as u64,
    })
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::path::PathBuf;

    use super::*;

    fn temp_file(name: &str, content: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("oxisort-watch-{name}-{}", std::process::id()));
        fs::write(&path, content).expect("write log");
        path
    }

    fn append(path: &Path, text: &str) {
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(path)
            .expect("open");
        file.write_all(text.as_bytes()).expect("append");
    }

    fn lines(text: &str, next: u64) -> Poll {
        Poll::Lines {
            text: text.into(),
            next,
        }
    }

    #[test]
    fn a_file_that_did_not_grow_has_nothing_new() {
        let path = temp_file("idle", "one\n");
        assert_eq!(poll(&path, 4), Poll::Idle);
        assert_eq!(poll(&path.with_extension("missing"), 4), Poll::Idle);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn only_the_lines_written_since_arrive() {
        let path = temp_file("lines", "one\n");
        append(&path, "two\nthree\n");
        assert_eq!(poll(&path, 4), lines("two\nthree\n", 14));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn a_line_still_being_written_waits_for_its_newline() {
        let path = temp_file("partial", "one\n");
        append(&path, "two\nthr");
        assert_eq!(poll(&path, 4), lines("two\n", 8));
        assert_eq!(poll(&path, 8), Poll::Idle);
        append(&path, "ee\n");
        assert_eq!(poll(&path, 8), lines("three\n", 14));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn a_shorter_file_means_a_new_log() {
        let path = temp_file("reset", "a long first session\n");
        assert_eq!(poll(&path, 100), Poll::Reset);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn a_burst_is_cut_into_chunks_of_whole_lines() {
        let line = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcde\n";
        let count = MAX_CHUNK as usize / line.len() * 2;
        let path = temp_file("burst", &line.repeat(count));
        let Poll::Lines { text, next } = poll(&path, 0) else {
            panic!("expected lines");
        };
        assert!(text.len() as u64 <= MAX_CHUNK);
        assert_eq!(next as usize, text.len());
        assert!(text.ends_with('\n'));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn watching_sends_new_lines_and_stops_when_cancelled() {
        let path = temp_file("watch", "old\n");
        let cancel = AtomicBool::new(false);
        let mut events = Vec::new();
        thread::scope(|scope| {
            scope.spawn(|| {
                watch(&path, 4, &cancel, &mut |event| {
                    events.push(event);
                    true
                });
            });
            thread::sleep(POLL * 2);
            append(&path, "new line\n");
            thread::sleep(POLL * 3);
            cancel.store(true, Ordering::SeqCst);
        });
        let expected = LogEvent::Append {
            text: "new line\n".into(),
        };
        assert_eq!(events, [expected]);
        let _ = fs::remove_file(path);
    }
}
