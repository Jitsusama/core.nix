//! Whether new work's words are said typed at the window's line,
//! and which refusals are of that word alone.
//!
//! The node keeps the word in the mark of a start it began, where
//! it saw his own login ask it, so the session that start made can
//! take its first words as his (mycelium's node/marks/started.rs).
//! Every line of `:Sprout` is one he typed, but a link alone is no
//! words of his: the session reads the work from the page it names,
//! and the node refuses the word of one, so it is never said of
//! one. What a link alone is, is read here as the node reads it.
//!
//! The node refuses the word too where it can't see his login ask,
//! and its command where it asks below a worker's socket. Each such
//! refusal says nothing was started, so the work is asked once more
//! without the word (sprout.rs), and they are known by how they
//! end, which is fixed where they are written.

use super::Sprout;

/// What each refusal of the word names, and how it ends: the
/// node's own, and its command's below a worker's socket.
const REFUSALS: [(&str, &str); 2] = [
    (
        "`typed_here`",
        "so nothing was started: leave `typed_here` out",
    ),
    (
        "--typed-here",
        "so nothing was started: ask again without it",
    ),
];

/// Whether `sprout`'s words are said typed at the window's line:
/// all are but a link alone, one word that opens as a link does.
pub(super) fn here(sprout: &Sprout) -> bool {
    let words = sprout.words.trim();
    let linked = words.starts_with("https://") || words.starts_with("http://");
    !linked || words.chars().any(char::is_whitespace)
}

/// Whether `why` nothing started, the line's parts, is that the
/// work said its words were typed, and nothing else of it.
pub(super) fn refused(why: &[String]) -> bool {
    let of_the_word = |said: &String| {
        let said = said.trim_end();
        let is = |(names, ends): &(&str, &str)| said.contains(names) && said.ends_with(ends);
        REFUSALS.iter().any(is)
    };
    why.len() == 2 && why.last().is_some_and(of_the_word)
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::Path;
    use std::process::Command;
    use std::thread::{self, JoinHandle};

    use serde_json::{Value, json};

    use super::super::tests::mend;
    use super::super::{Road, Sprout, Started, by_either};
    use crate::cells::tests::work;
    use crate::journal::tests::{gone, listening, next};
    use crate::shell::tests::stand_in;

    /// How the node refuses a sprout that says its words were typed
    /// where it can't see his login ask it (mycelium's
    /// node/marks/started.rs).
    const UNSEEN: &str = "`typed_here` says the person typed a sprout's words where it was \
        asked, which only the person's own login says, and the node can't see that login ask \
        this one, so nothing was started: leave `typed_here` out";

    /// How the node's command refuses the word below a worker socket
    /// (mycelium's main/sprouting.rs).
    const BELOW: &str = "--typed-here says at the node's own socket that the person typed a \
        sprout's words where it was asked, which a surface of theirs alone says; a worker's \
        session is none, so nothing was started: ask again without it";

    /// A link alone, which the node reads as no words of his.
    const LINK: &str = "https://github.com/o/r/pull/7";

    fn of(words: &str) -> Sprout {
        Sprout {
            words: words.to_owned(),
            ..mend()
        }
    }

    fn on_kestrel(by: Road) -> Started {
        Started {
            machine: "kestrel".to_owned(),
            held: "fc4a5671".to_owned(),
            address: None,
            by,
        }
    }

    /// The daemon's answer that the work started on the kestrel.
    fn sprouted() -> Value {
        json!({"id": 1, "sprouted": {"machine": "kestrel", "held": "fc4a5671"}})
    }

    /// The daemon's answer that its node refused the work, and `why`.
    fn unsprouted(why: &str) -> Value {
        json!({"id": 1, "error": {"code": "unsprouted", "message": why}})
    }

    /// A stand-in for the daemon at `socket`, which answers each
    /// asker in turn with the next of `answers` and gives the lines
    /// they asked.
    fn daemon(socket: &Path, answers: Vec<Value>) -> JoinHandle<Vec<Value>> {
        let listens = UnixListener::bind(socket).expect("a socket to listen on");
        thread::spawn(move || {
            let mut asked = Vec::new();
            for answer in answers {
                let Ok((stream, _)) = listens.accept() else {
                    break;
                };
                let mut lines = BufReader::new(stream);
                let mut line = String::new();
                let _ = lines.read_line(&mut line);
                let _ = writeln!(lines.into_inner(), "{answer}");
                asked.extend(serde_json::from_str::<Value>(&line).ok());
            }
            asked
        })
    }

    /// The lines the stand-in at `socket` was asked, an asker that
    /// says nothing sent first should one it waits on never have
    /// come.
    fn lines(socket: &Path, took: JoinHandle<Vec<Value>>) -> Vec<Value> {
        drop(UnixStream::connect(socket));
        took.join().expect("the daemon's stand-in ended")
    }

    /// `said` as a shell takes it between single quotes.
    fn quoted(said: &str) -> String {
        said.replace('\'', "'\\''")
    }

    /// A command standing in for the node's, which writes the words
    /// of each ask as a line of `asks` and says it started the work
    /// on the kestrel.
    fn counting(asks: &Path) -> Command {
        stand_in(&format!(
            "echo \"$0 $*\" >> '{}'; echo '{}'",
            asks.display(),
            json!({"Ok": {"Started": {"machine": "kestrel", "held": "fc4a5671"}}})
        ))
    }

    /// As [`counting`], but an ask that says the words were typed is
    /// refused: on its first line `said`, or on its second where
    /// `said` is none, as the command says what it was asked wrongly.
    fn refusing(asks: &Path, said: Option<&str>) -> Command {
        let refused = said.map_or_else(
            || format!("echo 'mycelium: {}' >&2; exit 2", quoted(BELOW)),
            |said| format!("echo '{}'", quoted(&json!({"Err": said}).to_string())),
        );
        stand_in(&format!(
            "echo \"$0 $*\" >> '{}'; case \" $0 $* \" in *' --typed-here '*) {refused};; \
             *) echo '{}';; esac",
            asks.display(),
            json!({"Ok": {"Started": {"machine": "kestrel", "held": "fc4a5671"}}})
        ))
    }

    /// What the journal is told of work asked once more without the
    /// word, the node having refused it in the words `why`.
    fn unvouched(why: &str) -> String {
        format!(
            "MESSAGE=new work is asked again without saying its words were typed here: {why}\n\
             PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_SPROUT_TYPED=unsaid\n\
             PORTAL_SPROUT_UNVOUCHED={why}\n"
        )
    }

    #[test]
    fn words_he_typed_are_said_typed_to_the_daemon_and_a_link_alone_is_not() {
        let (heard, journal, folder) = listening("sprout-typed-agents");
        // Each line he may type, and whether its words are his own.
        let typed = [
            ("mend the gate's hinge", true),
            ("look at https://github.com/o/r/pull/7", true),
            ("https://github.com/o/r/pull/7 and its tests", true),
            ("github.com/o/r/pull/7", true),
            (LINK, false),
            ("http://reef.example/gate", false),
            // The daemon takes the words with no space about them.
            ("  https://github.com/o/r/pull/7 ", false),
        ];
        for (nth, (words, his)) in typed.into_iter().enumerate() {
            let socket = folder.join(format!("agents-{nth}.sock"));
            let took = daemon(&socket, vec![sprouted()]);
            let unasked = stand_in("exit 7");
            let started = by_either(Some(&socket), unasked, &journal, work(), &of(words), None);
            assert_eq!(started, Ok(on_kestrel(Road::Agents)), "{words}: it starts");
            let mut line = json!({"id": 1, "ask": "sprout", "text": words,
                "needs": ["cloud"], "realm": "work"});
            if his {
                line["typed_here"] = json!(true);
            }
            assert_eq!(
                lines(&socket, took),
                [line],
                "{words}: the daemon is told his words were typed here, and a link alone \
                 is told so of never"
            );
        }
        assert_eq!(next(&heard), None, "and the journal is told nothing");
        gone(&folder);
    }

    #[test]
    fn words_he_typed_are_said_typed_to_the_command_and_a_link_alone_is_not() {
        let (_heard, journal, folder) = listening("sprout-typed-command");
        let asks = folder.join("asks");
        let asked = |words: &str| {
            let _ = std::fs::remove_file(&asks);
            let started = by_either(None, counting(&asks), &journal, work(), &of(words), None);
            assert_eq!(started, Ok(on_kestrel(Road::Command)), "{words}: it starts");
            std::fs::read_to_string(&asks).expect("the asks it wrote")
        };
        assert_eq!(
            asked("mend the gate's hinge"),
            "--realm work sprout -o json --need=cloud --typed-here -- mend the gate's hinge\n",
            "his words are said typed here, before the options end"
        );
        assert_eq!(
            asked(LINK),
            format!("--realm work sprout -o json --need=cloud -- {LINK}\n"),
            "a link alone is no words of his, and is asked as it was before"
        );
        gone(&folder);
    }

    #[test]
    fn work_refused_for_saying_its_words_were_typed_is_asked_of_the_command_once_more_without() {
        for (name, said) in [("unseen", Some(UNSEEN)), ("below", None)] {
            let (heard, journal, folder) = listening(&format!("sprout-untyped-{name}"));
            let asks = folder.join("asks");
            let node = refusing(&asks, said);
            let started = by_either(None, node, &journal, work(), &mend(), None);
            assert_eq!(
                started,
                Ok(on_kestrel(Road::Command)),
                "{name}: his work starts, vouched by nothing, and is never refused for the word"
            );
            let asked = std::fs::read_to_string(&asks).expect("the asks it wrote");
            assert_eq!(
                asked,
                "--realm work sprout -o json --need=cloud --typed-here -- mend the gate's hinge\n\
                 --realm work sprout -o json --need=cloud -- mend the gate's hinge\n",
                "{name}: asked with the word, then the same without it, and no oftener"
            );
            let entries: Vec<String> = std::iter::from_fn(|| next(&heard)).collect();
            let by_command =
                "MESSAGE=new work is asked by the node's command, not through agents: ";
            let why = said.map_or_else(|| format!("mycelium: {BELOW}"), str::to_owned);
            assert_eq!(entries.len(), 3, "{name}: three entries: {entries:?}");
            assert!(
                entries[0].starts_with(by_command) && entries[2].starts_with(by_command),
                "{name}: the journal is told of each ask's road: {entries:?}"
            );
            assert_eq!(
                entries[1],
                unvouched(&why),
                "{name}: and why it was asked again"
            );
            gone(&folder);
        }
    }

    #[test]
    fn work_the_daemon_s_node_refuses_for_the_word_is_asked_of_it_once_more_without() {
        let (heard, journal, folder) = listening("sprout-untyped-agents");
        let socket = folder.join("agents.sock");
        let took = daemon(&socket, vec![unsprouted(UNSEEN), sprouted()]);
        let unasked = stand_in("exit 7");
        let started = by_either(Some(&socket), unasked, &journal, work(), &mend(), None);
        assert_eq!(
            started,
            Ok(on_kestrel(Road::Agents)),
            "the start the daemon answered the second ask by"
        );
        let line = json!({"id": 1, "ask": "sprout", "text": "mend the gate's hinge",
            "needs": ["cloud"], "realm": "work"});
        let mut typed = line.clone();
        typed["typed_here"] = json!(true);
        assert_eq!(
            lines(&socket, took),
            [typed, line],
            "asked with the word, then the same without it"
        );
        assert_eq!(
            next(&heard),
            Some(unvouched(UNSEEN)),
            "the journal is told why it was asked again"
        );
        assert_eq!(next(&heard), None, "and of no command asked");
        gone(&folder);
    }

    #[test]
    fn a_refusal_that_stands_without_the_word_is_said_and_asked_no_third_time() {
        let (heard, journal, folder) = listening("sprout-untyped-twice");
        let socket = folder.join("agents.sock");
        let full = "kestrel is over its room for now";
        let answers = vec![unsprouted(UNSEEN), unsprouted(full), sprouted()];
        let took = daemon(&socket, answers);
        let unasked = stand_in("exit 7");
        let refused = by_either(Some(&socket), unasked, &journal, work(), &mend(), None);
        let why = ["not sprouted", full].map(str::to_owned);
        assert_eq!(
            refused,
            Err(why.to_vec()),
            "the second ask's refusal, as the node said it"
        );
        assert_eq!(
            lines(&socket, took).len(),
            2,
            "asked once more and no oftener"
        );
        assert_eq!(
            next(&heard),
            Some(unvouched(UNSEEN)),
            "the journal is told why it was asked again"
        );
        // A refusal that names the word nowhere is asked once, as
        // any is: a second ask could start it twice.
        let socket = folder.join("agents-full.sock");
        let took = daemon(&socket, vec![unsprouted(full), sprouted()]);
        let unasked = stand_in("exit 7");
        let refused = by_either(Some(&socket), unasked, &journal, work(), &mend(), None);
        assert_eq!(refused, Err(why.to_vec()), "the node's refusal");
        assert_eq!(lines(&socket, took).len(), 1, "asked once");
        assert_eq!(next(&heard), None, "and the journal told nothing");
        gone(&folder);
    }
}
