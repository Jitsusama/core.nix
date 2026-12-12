//! Words written where and as often as listed: those a node answers
//! before its store is read, the guarded words, and the sentence that
//! has a session load a quest.

use super::{before_its_tests, code, outside_its_tests, sources_that_run, src, uncommented, walk};

// On 11 December 2026 a room's rows ended where its machine was made
// at each start of its node: the node read its store's messages for
// half a minute and took no session's presence until it had. It now
// answers a few words while that read runs, and every other word
// waits for it, so none reads a part of the node's messages. The
// few are named in one file, and each socket reads its list at the
// one place it takes a line: a word added to either list, or a line
// taken past them, changes what is counted here.
#[test]
fn the_words_a_node_answers_before_its_store_is_read_are_named_once() {
    let node = src().join("node");
    let read = |file: &str| std::fs::read_to_string(node.join(file)).expect("a source of the node");
    let named = read("before_read.rs");
    let lists: Vec<&str> = (named.lines())
        .filter(|line| line.starts_with("pub(super) const "))
        .collect();
    assert_eq!(
        lists,
        [
            "pub(super) const NODE: [&str; 3] = [\"Present\", \"StartedBy\", \"Returns\"];",
            "pub(super) const WORKER: [&str; 1] = [\"Presence\"];",
        ],
        "the words answered before the read, on the node's socket and on a worker's"
    );
    let taken = |file: &str, list: &str| {
        let source = code(&read(file));
        (
            source.matches("at_start.next(").count(),
            source.matches(list).count(),
        )
    };
    assert_eq!(
        taken("mod.rs", "before_read::NODE"),
        (1, 1),
        "the node's socket holds each line to its list, once"
    );
    assert_eq!(
        taken("worker/mod.rs", "before_read::WORKER"),
        (2, 2),
        "a worker's socket holds its first line and each after a presence to its list"
    );
}

/// Each source under src, the command among them, whose code before
/// its tests, its comment lines struck, writes `word`: its path under
/// src, and how many times. A source that opens its tests with a
/// visibility word, as `pub(super) mod tests {`, is read whole, since
/// [`before_its_tests`] ends at `mod tests {` alone: a test there that
/// writes `word` is counted with its code.
fn sources_that_write(word: &str) -> Vec<(String, usize)> {
    let src = src();
    let mut found = Vec::new();
    walk(&src, &["tests", "tests.rs"], &mut found);
    let mut write: Vec<(String, usize)> = found
        .into_iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).expect("a source");
            let times = uncommented(&before_its_tests(&text)).matches(word).count();
            let under = path.strip_prefix(&src).expect("a source under src");
            (times > 0).then(|| (under.display().to_string(), times))
        })
        .collect();
    write.sort();
    write
}

/// The functions the guarded word's file gives, in its order: the
/// four outside the value, then those of the value's one `impl`.
const GUARDED_GIVES: [&str; 10] = [
    "is_a_name",
    "each_named",
    "once_each",
    "says_at_start",
    "started_with",
    "asked",
    "of_no_node",
    "said",
    "holds",
    "of",
];

// A lead's ruling of 11 December 2026: which networks are guarded is
// the word of the node of whoever judges a machine. This holds where
// under src the names that make that word, and the ask for it, are
// written, and how often: the maker a node is started with, in the
// command, once; the maker that reads a node's answer, where the
// command, a carry's hands and the watch of a shared quest's reach
// ask; the one for no answer, in the link, once; the ask and its
// answer, where the value puts and reads them and where the node
// answers, and the ask once more where a room's worker socket hands
// it to the node, so in no source of a link; the handing of it to a
// carry's hands, in their own file twice and in the node once; and
// in the command, its two asks, each where it is made and where it
// is called; that the list a node said is read once by the letters
// `guarded.said()`, where the node answers with it; and that a
// network is judged by the letters `guarded.holds(` in four places,
// three of the ground a carry lands on and one of what a machine
// declares. Those two are read by their letters alone, so they hold
// less than «no judge reads the list»: a read through the hands' own
// `guarded()`, off the field the node is started with, under a
// binding of another name, by the path form or wrapped over two
// lines moves neither count. In the value's own file it holds
// that the value is
// built five times, that this file gives four functions before
// the value's and one `impl` gives the value six, by their names in
// the file's order and not by where each stands,
// that the line over it derives no reading from bytes and the file
// names none, and that its maker named `of` is for tests alone. It
// does not hold what a caller hands a maker: a closure that answers
// for a node and asks none reads here as an ask. Nor does it hold
// what the link's end does with the word its node gave it.
#[test]
fn the_guarded_words_makers_and_its_ask_are_written_where_and_as_often_as_listed() {
    let at = |file: &str, times: usize| (file.to_owned(), times);
    assert_eq!(
        sources_that_write("Guarded::started_with"),
        [at("main.rs", 1)],
        "the maker a node is started with"
    );
    assert_eq!(
        sources_that_write("Guarded::asked"),
        [
            at("carry/through.rs", 1),
            at("main.rs", 2),
            at("share/reached.rs", 1)
        ],
        "the maker that reads a node's answer"
    );
    assert_eq!(
        sources_that_write("Guarded::of_no_node"),
        [at("link/mod.rs", 1)],
        "the maker for no answer"
    );
    let both = [at("guarded.rs", 1), at("node/mod.rs", 1)];
    let asked = [at("node/worker/reads.rs", 1)];
    let asked = [both.as_slice(), asked.as_slice()].concat();
    assert_eq!(sources_that_write("Request::Guarded"), asked, "the ask");
    assert_eq!(sources_that_write("Response::Guarded("), both, "its answer");
    assert_eq!(
        sources_that_write(".guarding("),
        [at("carry/through.rs", 2), at("node/carried/on.rs", 1)],
        "a carry's hands are handed it"
    );
    assert_eq!(
        sources_that_write("guarded_by("),
        [at("main.rs", 4)],
        "the command's ask: where it is made, and the three commands that put it"
    );
    assert_eq!(
        sources_that_write("guarded_by_its_node("),
        [at("main.rs", 2)],
        "the dialled end's ask, judged by account: where it is made, and its one call"
    );
    assert_eq!(
        sources_that_write("guarded.said()"),
        [at("node/mod.rs", 1)],
        "the list a node said is read by these letters where the node answers with it alone"
    );
    assert_eq!(
        sources_that_write("guarded.holds("),
        [at("carry/ground.rs", 3), at("declared.rs", 1)],
        "a network is judged by these letters in these places"
    );
    let guarded = std::fs::read_to_string(src().join("guarded.rs")).expect("a source");
    assert_eq!(
        guarded.matches("(Said::").count(),
        5,
        "the value is built this many times in its own file"
    );
    let gives: Vec<&str> = guarded
        .lines()
        .filter_map(|line| line.trim_start().split_once("fn "))
        .filter_map(|(before, after)| {
            let names = !before.trim_start().starts_with("//");
            names.then(|| after.split('(').next().unwrap_or(after))
        })
        .collect();
    assert_eq!(
        (guarded.matches("\nimpl ").count(), gives),
        (1, GUARDED_GIVES.to_vec()),
        "one `impl`, and the functions this file gives, in its order"
    );
    assert!(
        guarded.contains("#[derive(Debug, Clone, PartialEq, Eq)]\npub struct Guarded(Said);\n")
            && guarded.contains("\nenum Said {\n"),
        "what it holds is its own file's, and the line over it derives no reading from bytes"
    );
    assert!(
        !guarded.contains("Deserialize"),
        "nor does that file name the reading of one from bytes"
    );
    assert_eq!(
        guarded.matches("fn of(").count(),
        guarded
            .matches("    #[cfg(test)]\n    pub(crate) fn of(")
            .count(),
        "each maker named `of` there is for tests alone"
    );
}

// The lead's ruling of 11 December 2026: a sprout names the quest
// its session works at the node's own socket as at a worker's, and
// both tell that session to load it in one sentence, written once.
// Two copies would drift, and a harness reads the words. Counted by
// the letters `with quest load` in what runs: a sentence reworded
// past them in a second place moves nothing here.
#[test]
fn the_sentence_that_has_a_session_load_a_quest_is_written_once_in_the_sprouts_own_source() {
    let src = src();
    let written: Vec<(String, usize)> = sources_that_run(&src)
        .into_iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).expect("a source");
            let runs = uncommented(&outside_its_tests(&text));
            let times = runs.matches("with quest load").count();
            let named = path.strip_prefix(&src).expect("a source under src");
            (times > 0).then(|| (named.display().to_string(), times))
        })
        .collect();
    assert_eq!(
        written,
        [("sprout/quest.rs".to_owned(), 1)],
        "by these letters, the sentence is in src/sprout/quest.rs alone and once, for both \
         sockets"
    );
}
