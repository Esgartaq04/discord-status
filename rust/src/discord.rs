use serde_json::{json, Value};
use std::convert::Infallible;
use std::io::{self, Write};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Discord allows only these openings.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Playing = 0,
    Listening = 2,
    Watching = 3,
    Competing = 5,
}

/// `fields` are Discord's own activity fields; null ones are left out.
/// A length in ms gives the activity a progress bar, which starts again when it ends.
pub struct Activity {
    pub kind: Kind,
    pub fields: Value,
    pub length: Option<u64>,
}

pub enum Event {
    Slow,
    Accepted,
}

pub trait Connection: Write {
    /// Waits briefly. None when nothing arrived, an empty Vec when Discord closed the connection.
    fn receive(&mut self) -> io::Result<Option<Vec<u8>>>;
}

fn frame(op: u32, payload: &Value) -> Vec<u8> {
    let body = payload.to_string();
    let mut bytes = op.to_le_bytes().to_vec();
    bytes.extend((body.len() as u32).to_le_bytes());
    bytes.extend(body.as_bytes());
    bytes
}

fn take_frame(buffer: &mut Vec<u8>) -> Option<(u32, Value)> {
    let number = |at: usize| Some(u32::from_le_bytes(buffer.get(at..at + 4)?.try_into().ok()?));
    let (op, end) = (number(0)?, 8 + number(4)? as usize);
    let message = serde_json::from_slice(buffer.get(8..end)?).unwrap_or(Value::Null);
    buffer.drain(..end);
    Some((op, message))
}

fn set_activity(activity: &Activity) -> Value {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let mut body = activity.fields.clone();
    body["type"] = json!(activity.kind as u8);
    body["timestamps"] = match activity.length {
        Some(length) => json!({ "start": now, "end": now + length }),
        None => json!({ "start": now }),
    };
    if let Value::Object(fields) = &mut body {
        fields.retain(|_, value| !value.is_null());
    }
    json!({ "cmd": "SET_ACTIVITY", "nonce": now.to_string(), "args": { "pid": std::process::id(), "activity": body } })
}

/// Discord ties the activity to this connection, so this only returns when something goes wrong.
pub fn show_activity(
    connection: &mut impl Connection,
    client_id: &str,
    activity: &Activity,
    mut on_event: impl FnMut(Event),
) -> Result<Infallible, String> {
    let closed = |_| "Discord closed the connection, so the status is gone.".to_string();
    let opened = Instant::now();
    let (mut slow, mut accepted) = (false, false);
    let mut restart: Option<Instant> = None;
    let mut buffer = Vec::new();

    let hello = json!({ "v": 1, "client_id": client_id });
    connection.write_all(&frame(0, &hello)).map_err(closed)?;
    loop {
        let mut start = restart.is_some_and(|at| Instant::now() >= at);
        if let Some(bytes) = connection.receive().map_err(closed)? {
            if bytes.is_empty() {
                return Err(closed(io::ErrorKind::BrokenPipe.into()));
            }
            buffer.extend(bytes);
            while let Some((op, message)) = take_frame(&mut buffer) {
                if op == 3 {
                    connection.write_all(&frame(4, &message)).map_err(closed)?; // ping -> pong
                } else if op == 2 || message["evt"] == "ERROR" {
                    let reason = message["message"].as_str().or(message["data"]["message"].as_str());
                    return Err(format!("Discord refused: {}", reason.unwrap_or("no reason given")));
                } else if message["evt"] == "READY" {
                    start = true;
                } else if message["cmd"] == "SET_ACTIVITY" && !accepted {
                    accepted = true;
                    on_event(Event::Accepted);
                }
            }
        }
        if start {
            connection
                .write_all(&frame(1, &set_activity(activity)))
                .map_err(closed)?;
            restart = activity
                .length
                .map(|length| Instant::now() + Duration::from_millis(length));
        }
        if !accepted && !slow && opened.elapsed() > Duration::from_secs(3) {
            slow = true;
            on_event(Event::Slow);
        }
    }
}

const POLL: Duration = Duration::from_millis(50);

#[cfg(windows)]
mod platform {
    use super::*;
    use std::ffi::c_void;
    use std::fs::{File, OpenOptions};
    use std::io::Read;
    use std::os::windows::io::AsRawHandle;
    use std::ptr::null_mut;

    pub struct Pipe(File);

    #[link(name = "kernel32")]
    extern "system" {
        fn PeekNamedPipe(
            pipe: *mut c_void,
            buffer: *mut c_void,
            size: u32,
            read: *mut u32,
            available: *mut u32,
            left: *mut u32,
        ) -> i32;
    }

    pub fn open(number: u32) -> io::Result<Pipe> {
        const PIPE_BUSY: i32 = 231;
        let path = format!(r"\\.\pipe\discord-ipc-{number}");
        let mut tries = 0;
        loop {
            match OpenOptions::new().read(true).write(true).open(&path) {
                Err(err) if err.raw_os_error() == Some(PIPE_BUSY) && tries < 20 => {
                    tries += 1;
                    std::thread::sleep(POLL);
                }
                result => return result.map(Pipe),
            }
        }
    }

    impl Connection for Pipe {
        // Asks before reading, because a blocked read would also block writing to the same pipe.
        fn receive(&mut self) -> io::Result<Option<Vec<u8>>> {
            let mut available = 0;
            // SAFETY: the handle is open while self lives, and the unused outputs may be null.
            let ok = unsafe {
                PeekNamedPipe(
                    self.0.as_raw_handle(),
                    null_mut(),
                    0,
                    null_mut(),
                    &mut available,
                    null_mut(),
                )
            };
            if ok == 0 {
                return Err(io::Error::last_os_error());
            }
            if available == 0 {
                std::thread::sleep(POLL);
                return Ok(None);
            }
            let mut bytes = vec![0; available as usize];
            let count = self.0.read(&mut bytes)?;
            bytes.truncate(count);
            Ok(Some(bytes))
        }
    }

    impl Write for Pipe {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.write(bytes)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(()) // flushing a pipe waits until the other side has read everything
        }
    }
}

#[cfg(unix)]
mod platform {
    use super::*;
    use std::io::Read;
    use std::os::unix::net::UnixStream;

    pub fn open(number: u32) -> io::Result<UnixStream> {
        let folder = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
            .iter()
            .find_map(|name| std::env::var(name).ok());
        let folder = folder.unwrap_or_else(|| "/tmp".into());
        UnixStream::connect(format!("{folder}/discord-ipc-{number}"))
    }

    impl Connection for UnixStream {
        fn receive(&mut self) -> io::Result<Option<Vec<u8>>> {
            self.set_read_timeout(Some(POLL))?;
            let mut bytes = vec![0; 4096];
            match self.read(&mut bytes) {
                Ok(count) => {
                    bytes.truncate(count);
                    Ok(Some(bytes))
                }
                Err(err) if matches!(err.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => Ok(None),
                Err(err) => Err(err),
            }
        }
    }
}

/// Discord numbers its connections 0-9, one per running client.
pub fn connect() -> Result<impl Connection, String> {
    (0..10)
        .find_map(|number| platform::open(number).ok())
        .ok_or_else(|| "Could not reach Discord. Is the desktop app running?".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// Fake Discord: `reply` gets each message and returns the bytes to send back, or None to hang up.
    struct Fake<F> {
        reply: F,
        incoming: VecDeque<Option<Vec<u8>>>,
        received: Vec<(u32, Value)>,
    }

    impl<F: FnMut(u32, &Value) -> Vec<Option<Vec<u8>>>> Write for Fake<F> {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let (op, message) = take_frame(&mut bytes.to_vec()).unwrap();
            self.incoming.extend((self.reply)(op, &message));
            self.received.push((op, message));
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl<F: FnMut(u32, &Value) -> Vec<Option<Vec<u8>>>> Connection for Fake<F> {
        fn receive(&mut self) -> io::Result<Option<Vec<u8>>> {
            std::thread::sleep(Duration::from_millis(1));
            Ok(self.incoming.pop_front().map(Option::unwrap_or_default))
        }
    }

    fn run<F>(activity: Activity, reply: F) -> (String, usize, Vec<(u32, Value)>)
    where
        F: FnMut(u32, &Value) -> Vec<Option<Vec<u8>>>,
    {
        let mut fake = Fake {
            reply,
            incoming: VecDeque::new(),
            received: vec![],
        };
        let mut accepted = 0;
        let Err(message) = show_activity(&mut fake, "42", &activity, |_| accepted += 1);
        (message, accepted, fake.received)
    }

    fn ready() -> Vec<u8> {
        frame(1, &json!({ "cmd": "DISPATCH", "evt": "READY" }))
    }

    #[test]
    fn handshakes_answers_pings_and_sets_the_activity() {
        let activity = Activity {
            kind: Kind::Watching,
            fields: json!({ "name": "VS Code", "state": null }),
            length: None,
        };
        let (message, accepted, received) = run(activity, |op, _| match op {
            0 => {
                // READY split in two, with a ping glued to its end
                let mut bytes = ready();
                bytes.extend(frame(3, &json!({ "n": 7 })));
                let rest = bytes.split_off(5);
                vec![Some(bytes), Some(rest)]
            }
            1 => vec![Some(frame(1, &json!({ "cmd": "SET_ACTIVITY" }))), None],
            _ => vec![],
        });
        assert!(message.contains("closed the connection"));
        assert_eq!(accepted, 1);
        assert_eq!(received[0], (0, json!({ "v": 1, "client_id": "42" })));
        assert_eq!(received[1], (4, json!({ "n": 7 })));
        let sent = &received[2].1["args"]["activity"];
        assert_eq!((&sent["type"], &sent["name"]), (&json!(3), &json!("VS Code")));
        assert!(sent["timestamps"]["start"].is_u64() && sent["timestamps"].get("end").is_none());
        assert!(sent.get("state").is_none(), "Discord refuses null fields");
    }

    #[test]
    fn starts_a_song_again_when_it_ends_but_reports_it_once() {
        let mut sets = 0;
        let activity = Activity {
            kind: Kind::Listening,
            fields: json!({}),
            length: Some(20),
        };
        let (_, accepted, received) = run(activity, |op, _| {
            if op == 0 {
                return vec![Some(ready())];
            }
            sets += 1;
            if sets == 3 {
                vec![None]
            } else {
                vec![Some(frame(1, &json!({ "cmd": "SET_ACTIVITY" })))]
            }
        });
        assert_eq!((received.len(), accepted), (4, 1));
        let times = &received[1].1["args"]["activity"]["timestamps"];
        assert_eq!(times["end"].as_u64().unwrap() - times["start"].as_u64().unwrap(), 20);
    }

    #[test]
    fn passes_on_why_discord_refused() {
        let activity = Activity {
            kind: Kind::Playing,
            fields: json!({}),
            length: None,
        };
        let (message, accepted, _) = run(activity, |_, _| {
            vec![Some(frame(2, &json!({ "code": 4000, "message": "Invalid Client ID" })))]
        });
        assert_eq!((message.as_str(), accepted), ("Discord refused: Invalid Client ID", 0));
    }
}
