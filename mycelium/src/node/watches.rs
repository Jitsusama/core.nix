//! A watch held at the node's socket: the whole state, then each
//! change, for as long as its client stays.

use tokio::io::BufReader;

use super::{Shared, WATCH_PATIENCE, write};
use crate::group::Pattern;
use crate::store::Store;
use crate::wire::{Reply, Response};

/// Send a watch's client the whole state, then each change, until it
/// says anything more, hangs up or falls too far behind.
pub(super) async fn keep_watching<S: Store>(
    shared: &Shared<S>,
    groups: Option<&Pattern>,
    recent: usize,
    mut lines: tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    mut writing: tokio::net::unix::OwnedWriteHalf,
) {
    if write(&mut writing, &Reply::Ok(Response::Watching))
        .await
        .is_err()
    {
        return;
    }
    let (id, mut events) = shared.watch(groups, recent);
    loop {
        tokio::select! {
            event = events.recv() => {
                let Some(event) = event else { break };
                let written = tokio::time::timeout(WATCH_PATIENCE, write(&mut writing, &event)).await;
                if !matches!(written, Ok(Ok(()))) {
                    break;
                }
            }
            // A watch's client says nothing more; anything it does send,
            // or its hanging up, ends the watch.
            _ = lines.next_line() => break,
        }
    }
    shared.unwatch(id);
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use serde_json::{Value, json};

    use super::super::tests::{alone_with, bare};
    use crate::client::Client;
    use crate::group::Group;
    use crate::record::{Intent, Message};
    use crate::store::Store;
    use crate::store::memory::Memory;
    use crate::wire::{Draft, Event, Request, Response};

    /// How long a test waits on a node before failing. Each wait ends
    /// the moment what it waits for happens, so this only bounds a hang.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// A watch of every group that asks for messages alone, in the
    /// words a session's own watch of its messages asks it by.
    const ALONE: &str = r#"{"Watch":{"groups":">","recent":32,"messages_only":true}}"#;

    /// A watch asked of a node's socket in the frame's own words, as a
    /// client built apart from this crate writes one, so a word this
    /// build's own asking would leave out or add is still asked.
    struct Asked(BufReader<UnixStream>);

    impl Asked {
        /// Asks the node at `socket` for the watch `frame` says, once
        /// the node says it watches.
        fn of(socket: &Path, frame: &str) -> Self {
            let mut stream = UnixStream::connect(socket).expect("the watch connects");
            let bound = stream.set_read_timeout(Some(PATIENCE));
            bound.expect("a bound on each read");
            writeln!(stream, "{frame}").expect("the frame is written");
            let mut asked = Self(BufReader::new(stream));
            let watching: Value = asked.said();
            assert_eq!(watching, json!({"Ok": "Watching"}), "{frame}");
            asked
        }

        /// The next line the node says, read as `T`.
        fn said<T: serde::de::DeserializeOwned>(&mut self) -> T {
            let mut line = String::new();
            let read = self.0.read_line(&mut line);
            read.expect("the node says a line in time");
            serde_json::from_str(&line).unwrap_or_else(|_| panic!("a line that reads: {line:?}"))
        }

        /// The next change the watch is sent.
        fn next(&mut self) -> Event {
            self.said()
        }

        /// Reads on until a change `is`, answering it.
        fn until(&mut self, is: impl Fn(&Event) -> bool) -> Event {
            loop {
                let event = self.next();
                if is(&event) {
                    return event;
                }
            }
        }
    }

    /// A presence of the session `id`, which goes by `address`.
    fn presence(id: &str, address: &str) -> Value {
        json!({"session": id, "addresses": [address], "at": "2026-12-16T07:00:00Z"})
    }

    /// A node of skiff alone in `dir`, one session of its own present,
    /// with its store and its socket.
    fn node(
        dir: &Path,
    ) -> (
        Memory,
        PathBuf,
        tokio::sync::oneshot::Sender<()>,
        tokio::task::JoinHandle<std::io::Result<()>>,
    ) {
        let socket = dir.join("mycelium").join("work.sock");
        let store = Memory::default();
        store.start_here("01a1", presence("01a1", "4UHC5Q"), true);
        let (stop, node) = alone_with(&store, &socket, bare(dir.join("steer"), None));
        (store, socket, stop, node)
    }

    /// Sends `text` to the session that goes by 4UHC5Q through the
    /// node at `socket`, answering the message as the node kept it.
    fn sent(socket: &Path, text: &str) -> Box<Message> {
        let mut sender = Client::connect(socket).expect("the sender connects");
        let draft = Draft {
            from: "joel".to_owned(),
            groups: vec![Group::new("peer.4uhc5q").expect("a valid group")],
            intent: Some(Intent::Fyi),
            text: text.to_owned(),
            re: None,
            realm: None,
            proposes: false,
        };
        match sender.ask(&Request::Send(draft)).expect("the node answers") {
            Ok(Response::Sent(sent)) => sent,
            other => panic!("the node sends the message: {other:?}"),
        }
    }

    /// Has a session of tern's come to the node's store and go from
    /// it, returning once `witness`, a watch that hears sessions, was
    /// told of each: the node tells every watch a change in one
    /// order, so whatever it tells another watch of these two it has
    /// told by then.
    fn comes_and_goes(store: &Memory, witness: &mut Asked) {
        store.start_elsewhere("02b2", "tern", presence("02b2", "LANE02"));
        witness.until(
            |event| matches!(event, Event::SessionChanged { session } if session.id == "02b2"),
        );
        let gone = store.remove_presence("02b2", "tern");
        gone.expect("the presence is let go");
        witness.until(|event| matches!(event, Event::SessionForgotten { id } if id == "02b2"));
    }

    /// Waits for what a test read of its node on a thread of its own,
    /// then for the node to stop.
    async fn ended(
        read: tokio::task::JoinHandle<()>,
        stop: tokio::sync::oneshot::Sender<()>,
        node: tokio::task::JoinHandle<std::io::Result<()>>,
    ) {
        let read = tokio::time::timeout(PATIENCE, read).await;
        read.expect("the node answers in time")
            .expect("the client's checks pass");
        drop(stop);
        let stopped = node.await.expect("the node runs to its end");
        assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
    }

    // On 16 December 2026 a session's watch of its messages was sent
    // every session there was as it opened, a line of 10 MiB among
    // 2,000 sessions, and read none of it. A watch that asks for
    // messages alone is sent the latest of them first, and no session.
    #[tokio::test]
    async fn a_watch_that_asked_for_messages_alone_is_sent_no_session_as_it_opens() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (_store, socket, stop, node) = node(dir.path());
        let read = tokio::task::spawn_blocking(move || {
            let said = sent(&socket, "how far along?");
            let mut alone = Asked::of(&socket, ALONE);
            let Event::MessagesChanged { messages } = alone.next() else {
                panic!("the first thing it is sent is its messages, and no session");
            };
            let ids: Vec<&str> = messages.iter().map(|one| one.id.as_str()).collect();
            assert_eq!(ids, [said.id.as_str()], "the latest messages, as any watch");
        });
        ended(read, stop, node).await;
    }

    // And each session that came, changed or went was sent whole to
    // every such watch, 43 GB an hour among 500 sessions. A watch
    // that asks for messages alone is sent none of them: the first
    // thing it is told after its first state is a message.
    #[tokio::test]
    async fn a_watch_that_asked_for_messages_alone_is_sent_no_session_that_comes_or_goes() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (store, socket, stop, node) = node(dir.path());
        let read = tokio::task::spawn_blocking(move || {
            let mut alone = Asked::of(&socket, ALONE);
            alone.until(|event| matches!(event, Event::MessagesChanged { .. }));
            let mut witness = Asked::of(&socket, r#"{"Watch":{}}"#);
            comes_and_goes(&store, &mut witness);
            let said = sent(&socket, "how far along?");
            assert_eq!(
                alone.next(),
                Event::Message { message: said },
                "no session that came or went is told before the message"
            );
        });
        ended(read, stop, node).await;
    }

    // A watch that leaves the word out, or says it as false, is one
    // from before the word or one that reads sessions: it is sent
    // every session first, then its messages, and each session that
    // comes and each that goes, as every watch was.
    #[tokio::test]
    async fn a_watch_that_asks_for_no_messages_alone_is_sent_sessions_as_every_watch_was() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (store, socket, stop, node) = node(dir.path());
        let read = tokio::task::spawn_blocking(move || {
            for frame in [
                r#"{"Watch":{"groups":">","recent":32}}"#,
                r#"{"Watch":{"groups":">","recent":32,"messages_only":false}}"#,
            ] {
                let mut watch = Asked::of(&socket, frame);
                let Event::SessionsChanged { sessions } = watch.next() else {
                    panic!("it starts with every session: {frame}");
                };
                let addresses: Vec<&str> =
                    sessions.iter().map(|one| one.address.as_str()).collect();
                assert_eq!(addresses, ["4UHC5Q"], "{frame}");
                let messages = watch.next();
                let is_messages = matches!(messages, Event::MessagesChanged { .. });
                assert!(is_messages, "then its messages: {messages:?}");
                comes_and_goes(&store, &mut watch);
            }
        });
        ended(read, stop, node).await;
    }
}
