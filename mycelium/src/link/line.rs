//! The first line read off a link, held to a most length.
//!
//! A link's first line is read before any membership has admitted the
//! end that sent it. It is a hello, a few hundred bytes, and is held to
//! [`HELLO_MOST`]: a longer one ends the reading, and its link never
//! stood. A hello can so never grow past that most, since an end built
//! from here on ends the link at a longer one before it reads what
//! version it says.
//!
//! That bounds one thing: what an end that never ends its first line
//! has this one keep. It is no bound on whoever reaches a link. A
//! membership checks only what an end says of itself, and this end
//! says its realm first, so an end that reaches one can say a hello
//! that is admitted and then send a line that never ends. Nor does the
//! reading wait on admission: the lines after the first are read as
//! they come, while the link is still judging the hello, until an end
//! turned away has its reading dropped.
//!
//! No line after the first has a most yet. One frame an end sends as
//! it should has no largest: a `Holds`, which a look cuts at 4 MiB of
//! keys and states, but which is longer where one file's state is,
//! where it answers with the deletions an end took, and where a
//! worker's settled versions are joined into it. A `Have` names no
//! more than 48 MiB of message ids and 8 MiB of its machine's living
//! sessions, so its line is under 57 MiB. A `Replies` says no more
//! than 4 MiB of a talk at a look, the rest at the looks after. A
//! `File` sent whole, to an end built before pieces, carries no more
//! than 32 MiB of the file, so its line is under 45 MiB but for the
//! file's state, which is as long as the machines its version names. A
//! most over every line would end the links that carry those. So each
//! is to be bounded where it is made, and only then is every line held
//! to a most, an end failing its own write of a longer one.

use std::io;

use tokio::io::{AsyncBufReadExt as _, AsyncRead, AsyncReadExt as _, BufReader};

/// The most a link's first line may be, in kibibytes, as it is said.
const HELLO_MOST_KIB: usize = 64;

/// The most bytes a link's first line may be, its ending apart. A hello
/// says a machine, a realm and what its end can do in a few hundred
/// bytes, so this leaves it room to grow a hundredfold.
pub(super) const HELLO_MOST: usize = HELLO_MOST_KIB * 1024;

/// How many bytes of a first line past the most are said, to show how
/// it began.
const BEGAN_SHOWN: usize = 64;

/// The lines the other end of a link writes, the first held to
/// [`HELLO_MOST`].
pub(super) struct Lines<R> {
    reading: tokio::io::Lines<BufReader<R>>,
    /// The first line as far as it has been read, until it has been
    /// read whole; none from then on.
    first: Option<Vec<u8>>,
}

impl<R: AsyncRead + Unpin> Lines<R> {
    /// The lines read off `reading`.
    pub(super) fn new(reading: R) -> Self {
        Self {
            reading: BufReader::new(reading).lines(),
            first: Some(Vec::new()),
        }
    }

    /// The next line, without its ending, or none once the other end
    /// has left. The first is read no further than [`HELLO_MOST`] and
    /// its ending: one that is longer, ended or not, is an error that
    /// says the most and how the line began. Every line after it is
    /// read to its end, however long.
    ///
    /// A read of the first line let go before it ends loses nothing:
    /// what it read is kept, and the next takes it up from there, held
    /// to the same most. A read of a later line let go loses what it
    /// read, as [`tokio::io::Lines`] does.
    ///
    /// # Errors
    ///
    /// When the reading fails, a line isn't UTF-8, or the first line
    /// is longer than [`HELLO_MOST`].
    pub(super) async fn next_line(&mut self) -> io::Result<Option<String>> {
        let Some(line) = self.first.as_mut() else {
            return self.reading.next_line().await;
        };
        let ended = HELLO_MOST + "\r\n".len();
        let left = u64::try_from(ended.saturating_sub(line.len())).map_err(io::Error::other)?;
        // Read off the reader the later lines come off, which has
        // handed none out yet.
        self.reading
            .get_mut()
            .take(left)
            .read_until(b'\n', line)
            .await?;
        let Some(mut line) = self.first.take().filter(|line| !line.is_empty()) else {
            return Ok(None);
        };
        if line.last() == Some(&b'\n') {
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
        }
        if line.len() > HELLO_MOST {
            let began = String::from_utf8_lossy(line.get(..BEGAN_SHOWN).unwrap_or(&line));
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "the other end sent a first line of more than {HELLO_MOST_KIB} KiB, the most \
                     one may be; it began {began:?}"
                ),
            ));
        }
        String::from_utf8(line).map(Some).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "stream did not contain valid UTF-8",
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::Arc;
    use std::time::Duration;

    use serde_json::Value;
    use tokio::io::{AsyncWriteExt as _, DuplexStream, WriteHalf};
    use tokio::sync::mpsc::UnboundedReceiver;
    use tokio::task::JoinHandle;

    use crate::link::frames::read_and_sent::Reader;
    use crate::link::membership::{Hello, Membership as _, Realm};
    use crate::link::{Connection, Ending, Frame, failure_said, never_stood, read_frames, run};
    use crate::store::memory::Memory;

    use super::HELLO_MOST;

    /// How long a test waits on what should come at once before it fails
    /// rather than hang.
    const GUARD: Duration = Duration::from_secs(30);

    /// The frames read of what an end writes: each of `written` in turn,
    /// and then nothing, its end left open as an end that never ends a
    /// line leaves its own.
    fn read_of(written: Vec<Vec<u8>>) -> (UnboundedReceiver<io::Result<Frame>>, Reader) {
        read_as(written, false)
    }

    /// The frames read of what an end writes before it leaves: each of
    /// `written` in turn, and then its end closed.
    fn read_of_one_that_leaves(
        written: Vec<Vec<u8>>,
    ) -> (UnboundedReceiver<io::Result<Frame>>, Reader) {
        read_as(written, true)
    }

    /// The frames read of what an end writes, which `leaves` after or
    /// stays.
    fn read_as(
        written: Vec<Vec<u8>>,
        leaves: bool,
    ) -> (UnboundedReceiver<io::Result<Frame>>, Reader) {
        let (far, near) = tokio::io::duplex(64 * 1024);
        let (_, mut writing) = tokio::io::split(far);
        tokio::spawn(async move {
            for bytes in written {
                if writing.write_all(&bytes).await.is_err() {
                    return;
                }
            }
            if leaves {
                let _ = writing.shutdown().await;
            } else {
                std::future::pending::<()>().await;
            }
        });
        read_frames(
            Box::new(near),
            (Arc::default(), Arc::default()),
            Arc::default(),
        )
    }

    /// What a reading says next of `frames`, a frame read told only as
    /// one, since a failure mustn't print a line of the most.
    async fn said_next(
        frames: &mut UnboundedReceiver<io::Result<Frame>>,
    ) -> Option<Result<&'static str, String>> {
        next(frames)
            .await
            .map(|frame| frame.map(|_| "a frame").map_err(|error| error.to_string()))
    }

    /// The next of `frames`, which a test fails without rather than hang.
    async fn next(frames: &mut UnboundedReceiver<io::Result<Frame>>) -> Option<io::Result<Frame>> {
        tokio::time::timeout(GUARD, frames.recv())
            .await
            .expect("the reading says something of what was written")
    }

    /// `frame` as the line an end writes of it.
    fn line(frame: &Frame) -> Vec<u8> {
        let mut line = serde_json::to_vec(frame).expect("a frame is said as JSON");
        line.push(b'\n');
        line
    }

    /// A hello whose line is `len` bytes, its ending apart: its machine's
    /// name is as long as that takes.
    fn hello_of(len: usize) -> Vec<u8> {
        let named = |machine: String| {
            line(&Frame::Hello(Hello {
                machine,
                ..Realm {
                    name: "work".to_owned(),
                    machine: String::new(),
                }
                .hello()
            }))
        };
        let unnamed = named(String::new()).len() - "\n".len();
        named("k".repeat(len - unnamed))
    }

    /// What a reading says of a first line that began `began` and is
    /// past the most one may be.
    fn past(began: &str) -> String {
        format!(
            "the other end sent a first line of more than 64 KiB, the most one may be; it began \
             {began:?}"
        )
    }

    // Our council on the bound of the asks an outbox keeps (F34): a line
    // was read to its end however long, so an end that never ended its
    // first one, before any membership had admitted it, had this one
    // keep all it sent.
    #[tokio::test]
    async fn a_hello_that_never_ends_ends_the_reading() {
        let (mut frames, _reader) = read_of(vec![vec![b'a'; 1024 * 1024]]);
        let ended = next(&mut frames).await;
        assert!(
            matches!(&ended, Some(Err(error)) if error.kind() == io::ErrorKind::InvalidData),
            "a mebibyte of a first line with no end to it ends the reading: {:?}",
            ended.map(|frame| frame.map(|_| "a frame"))
        );
        // What ends it is what its link fails with, so it says the most
        // and how the line began.
        assert_eq!(
            ended.and_then(Result::err).map(|error| error.to_string()),
            Some(past(&"a".repeat(64)))
        );
        // The other end is still there, most of its mebibyte unsent, and
        // none of that is read.
        assert!(
            next(&mut frames).await.is_none(),
            "the reading is over, and reads no more of the line"
        );
        a_first_read_let_go_is_taken_up_where_it_left().await;
    }

    /// Our council on the most a link's first line may be (F20): a read
    /// of the first line let go before the line ends is taken up by the
    /// next where it left, still held to the most. No reading of a link
    /// lets one go, so nothing reaches this but the lines themselves.
    async fn a_first_read_let_go_is_taken_up_where_it_left() {
        let (mut far, near) = tokio::io::duplex(2 * HELLO_MOST);
        let mut lines = super::Lines::new(near);
        far.write_all(b"a")
            .await
            .expect("the far end writes a byte");
        assert!(
            tokio::time::timeout(Duration::ZERO, lines.next_line())
                .await
                .is_err(),
            "a first line with no end yet isn't read"
        );
        far.write_all(&vec![b'a'; HELLO_MOST + "\n".len()])
            .await
            .expect("the far end writes the rest of a line past the most");
        let read = tokio::time::timeout(GUARD, lines.next_line())
            .await
            .expect("a first line past the most ends the read that takes it up");
        assert_eq!(
            read.map_err(|error| error.to_string()),
            Err(past(&"a".repeat(64))),
            "the byte the read let go read counts toward the most"
        );
    }

    /// A message of `body`, as a frame after a hello.
    fn message(body: String) -> Frame {
        Frame::Message {
            id: "m".to_owned(),
            body: Value::String(body),
            path: Vec::new(),
        }
    }

    // The same finding: the most is kept to the byte, and is the first
    // line's alone.
    #[tokio::test]
    async fn a_hello_a_byte_past_the_most_ends_the_reading_though_it_ends() {
        // What stays as it was rides here, since alone it would pass
        // without the most. A line after the first has no most yet, as
        // none had: one sixteen times a hello's most is read whole.
        let long = message("a".repeat(16 * HELLO_MOST));
        let (mut frames, _reader) = read_of(vec![hello_of(HELLO_MOST), line(&long)]);
        assert!(
            matches!(next(&mut frames).await, Some(Ok(Frame::Hello(_)))),
            "a hello of the most bytes one may be is read"
        );
        assert!(
            matches!(next(&mut frames).await, Some(Ok(read)) if read == long),
            "and a line after it of far more"
        );
        // And a first line that isn't UTF-8 ends the reading in the
        // words it did, which one read as JSON wouldn't.
        let (mut frames, _reader) = read_of(vec![b"\xff\xfe\n".to_vec()]);
        assert_eq!(
            said_next(&mut frames).await,
            Some(Err("stream did not contain valid UTF-8".to_owned())),
            "a first line that isn't UTF-8 ends the reading"
        );

        let longer = hello_of(HELLO_MOST + 1);
        let began = String::from_utf8_lossy(&longer[..64]).into_owned();
        let (mut frames, _reader) = read_of(vec![longer]);
        assert_eq!(
            said_next(&mut frames).await,
            Some(Err(past(&began))),
            "a hello a byte longer ends the reading, though it ends"
        );
    }

    // The same finding: a line's ending is apart from the most,
    // whichever of the two it is.
    #[tokio::test]
    async fn a_hello_a_carriage_return_ends_too_is_held_to_the_same_most() {
        let after = message("after".to_owned());
        let mut ended_long = hello_of(HELLO_MOST);
        ended_long.truncate(HELLO_MOST);
        let mut returned = ended_long.clone();
        ended_long.extend_from_slice(b"\r\n");
        let (mut frames, _reader) = read_of(vec![ended_long, line(&after)]);
        assert!(
            matches!(next(&mut frames).await, Some(Ok(Frame::Hello(_)))),
            "a hello of the most bytes is read where a carriage return ends it too"
        );
        assert!(
            matches!(next(&mut frames).await, Some(Ok(read)) if read == after),
            "and the line after it, from where the hello's ending left the reading"
        );

        let longer = hello_of(HELLO_MOST + 1);
        let began = String::from_utf8_lossy(&longer[..64]).into_owned();
        let mut longer_ended_long = longer[..=HELLO_MOST].to_vec();
        longer_ended_long.extend_from_slice(b"\r\n");
        let (mut frames, _reader) = read_of(vec![longer_ended_long]);
        assert_eq!(
            said_next(&mut frames).await,
            Some(Err(past(&began))),
            "a hello a byte longer ends the reading where a carriage return ends it too"
        );
        // A carriage return that no newline follows is the line's own,
        // as it was, so a hello of the most with one is a byte past.
        returned.push(b'\r');
        let (mut frames, _reader) = read_of_one_that_leaves(vec![returned]);
        assert_eq!(
            said_next(&mut frames).await,
            Some(Err(past(&began))),
            "a carriage return its end leaves after counts toward the most"
        );
    }

    // The same finding: an end that leaves before it ends its line has
    // said a line all the same, held to the same most.
    #[tokio::test]
    async fn a_hello_its_end_leaves_unended_is_held_to_the_same_most() {
        let unended = hello_of(HELLO_MOST)[..HELLO_MOST].to_vec();
        let (mut frames, _reader) = read_of_one_that_leaves(vec![unended]);
        assert_eq!(
            said_next(&mut frames).await,
            Some(Ok("a frame")),
            "a hello of the most bytes is read where the other end leaves before it ends it"
        );

        let longer = hello_of(HELLO_MOST + 1);
        let began = String::from_utf8_lossy(&longer[..64]).into_owned();
        let longer_unended = longer[..=HELLO_MOST].to_vec();
        let (mut frames, _reader) = read_of_one_that_leaves(vec![longer_unended]);
        assert_eq!(
            said_next(&mut frames).await,
            Some(Err(past(&began))),
            "a hello a byte longer ends the reading where the other end leaves before it ends it"
        );
    }

    // The same finding: how a line past the most began is the other
    // end's to choose, so what a log can't hold of it is said escaped.
    #[tokio::test]
    async fn how_a_hello_past_the_most_began_is_said_escaped() {
        let mut odd = b"\x1b[2J\xff".to_vec();
        odd.resize(HELLO_MOST + 1, b'a');
        odd.push(b'\n');
        let (mut frames, _reader) = read_of(vec![odd]);
        // Said here as it is written, rather than as the reading makes
        // it, so the escape is asked for and not only matched.
        assert_eq!(
            said_next(&mut frames).await,
            Some(Err(format!(
                "the other end sent a first line of more than 64 KiB, the most one may be; it \
                 began \"\\u{{1b}}[2J\u{fffd}{}\"",
                "a".repeat(59)
            ))),
            "how a line began is said with its escape escaped and what isn't UTF-8 replaced"
        );
    }

    /// Skiff's end of a link run over a pipe, and the far end's way to
    /// write to it; what skiff writes is read and let go, so its end
    /// never waits on a pipe nobody empties. Its link waits on a hello
    /// as long as one takes, so only what is written ends it.
    fn skiff_linked() -> (JoinHandle<io::Result<Ending>>, WriteHalf<DuplexStream>) {
        let (near, far) = tokio::io::duplex(64 * 1024);
        let (reading, writing) = tokio::io::split(near);
        let (mut far_reading, far_writing) = tokio::io::split(far);
        tokio::spawn(async move {
            let _ = tokio::io::copy(&mut far_reading, &mut tokio::io::sink()).await;
        });
        let connection = Connection {
            reading: Box::new(reading),
            writing: Box::new(writing),
            keep: Box::new(()),
            said: None,
            releases: false,
            worker: false,
            keeps_copies: None,
            hello_within: None,
            named: None,
            booked: None,
            lined: None,
            way: None,
            reached: None,
        };
        let skiff = Realm {
            name: "work".to_owned(),
            machine: "skiff".to_owned(),
        };
        let link =
            tokio::spawn(
                async move { run(Memory::default(), &skiff, connection, None, None).await },
            );
        (link, far_writing)
    }

    // Our council on the most a line may be (F28): the reading ended in
    // an error, and nothing showed a link ending on it in words a person
    // reads, nor what the node, which asks whether a link ever stood,
    // was told of it. Any first line refused is turned away so, as it
    // was; this holds one past the most among them, in its own words.
    #[tokio::test]
    async fn a_link_ended_by_its_first_line_never_stood_and_says_how_it_began() {
        let (link, mut far) = skiff_linked();
        let mut long = vec![b'a'; HELLO_MOST + 1];
        long.push(b'\n');
        far.write_all(&long)
            .await
            .expect("the far end writes a first line a byte past the most");
        let error = tokio::time::timeout(GUARD, link)
            .await
            .expect("a first line past the most it may be ends its link")
            .expect("the link's end runs to its end")
            .expect_err("a link ended by a first line past its most fails");
        assert_eq!(failure_said(&error), past(&"a".repeat(64)));
        assert!(
            never_stood(&error),
            "a link ended by its first line never stood, as one whose hello is refused"
        );
    }
}
