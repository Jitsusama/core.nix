//! Words written where and as often as listed: those a node answers
//! before its store is read, the guarded words, and the sentence that
//! has a session load a quest.

use super::{
    before_its_tests, body_of, code, outside_its_tests, sources_that_run, src, uncommented, walk,
};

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
            "pub(super) const NODE: [&str; 5] = [\"Present\", \"StartedBy\", \"Returns\", \"Keeps\", \"Guarded\"];",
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
/// four outside the value, those of the one `impl` of a node's own
/// word, those of the value's one `impl`, then those of what a
/// link's end keeps of it.
const GUARDED_GIVES: [&str; 24] = [
    "is_a_name",
    "each_named",
    "once_each",
    "says_at_start",
    "started_with",
    "word",
    "of",
    "asked",
    "read_by",
    "of_no_node",
    "answered",
    "said",
    "holds",
    "may_hold",
    "of",
    "from",
    "asking",
    "now",
    "ask_again",
    "keeps",
    "asks_where_unanswered",
    "asks_now",
    "idle",
    "until",
];

// A lead's ruling of 11 December 2026: which networks are guarded is
// the word of the node of whoever judges a machine. This holds where
// under src the names that make that word, and the ask for it, are
// written, and how often: the maker of a node's own word, which a
// node is started with, in the command, once; the maker that reads a
// node's answer, where the
// command, a carry's hands and the watch of a shared quest's reach
// ask; the one for no answer, in the link, once; the ask and its
// answer, where the value puts and reads them and where the node
// answers, and the ask once more where a room's worker socket hands
// it to the node, so in no source of a link; the handing of it to a
// carry's hands, in their own file twice and in the node once; and
// in the command, its two asks, each where it is made and where it
// is called; that the list a node said is read once by the letters
// `guarded.word().said()`, where the node answers with it; and that a
// network is judged by the letters `guarded.holds(` in one place,
// where a machine is given a worker's standing by what it declares,
// and by the letters `guarded.may_hold(` in four, three of the
// ground a carry lands on and one where a machine is held to a
// worker's rules by what it declares. Those are read by their
// letters alone, so they hold
// less than «no judge reads the list»: a read through the hands' own
// `guarded()`, off the field the node is started with, under a
// binding of another name, by the path form or wrapped over two
// lines moves neither count. In the value's own file it holds
// that the value is
// built five times, that a node's own word holds the value in a
// field of its own file's and is built of networks once, that this
// file gives four functions before the first `impl`, one `impl`
// gives a node's own word three, one gives the value seven and two
// more give what a link's end keeps of it nine, by their names in
// the file's order and not by where each stands,
// that the line over it derives no reading from bytes and the file
// names none, and that its maker named `of` is for tests alone. It
// does not hold what a caller hands a maker: a closure that answers
// for a node and asks none reads here as an ask. What a link's end
// does with the word its node gave it is the case below's.
#[test]
fn the_guarded_words_makers_and_its_ask_are_written_where_and_as_often_as_listed() {
    let at = |file: &str, times: usize| (file.to_owned(), times);
    assert_eq!(
        sources_that_write("Guards::started_with"),
        [at("main.rs", 1)],
        "the maker of a node's own word, which a node is started with"
    );
    assert_eq!(
        sources_that_write("Guarded::asked"),
        [at("carry/through.rs", 1), at("main.rs", 1)],
        "the maker that reads a node's answer, and says where it read none"
    );
    assert_eq!(
        sources_that_write("Guarded::of_no_node"),
        [at("link/node_away.rs", 1)],
        "the maker for no answer"
    );
    let both = [at("guarded.rs", 1), at("node/mod.rs", 1)];
    let asked = [both.as_slice(), &[at("node/worker/reads.rs", 1)]].concat();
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
        [at("main.rs", 3)],
        "the dialled end's ask, judged by account: where it is made, and its two calls, as \
         the end starts and each time after"
    );
    assert_eq!(
        sources_that_write("guarded.word().said()"),
        [at("node/mod.rs", 1)],
        "the list a node said is read by these letters where the node answers with it alone"
    );
    assert_eq!(
        sources_that_write("guarded.holds("),
        [at("declared/standing.rs", 1)],
        "a network gives a worker's standing by these letters in this place"
    );
    assert_eq!(
        sources_that_write("guarded.may_hold("),
        [at("carry/ground.rs", 3), at("declared/standing.rs", 1)],
        "a network holds to a worker's rules by these letters in these places"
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
        (4, GUARDED_GIVES.to_vec()),
        "the `impl` of a node's own word, the value's and the two of what an end keeps, and \
         the functions this file gives"
    );
    assert!(
        guarded.contains("\npub struct Guards(Guarded);\n"),
        "a node's own word holds the value in a field its own file alone fills"
    );
    assert_eq!(
        guarded.matches("Self(Guarded(").count(),
        1,
        "and is built of networks once, where a node is started with them"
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

// Our council 000016: a command whose ask read no answer judged in
// silence, so the maker a command asks by says where it read none.
// This holds where the maker that says nothing of that is written:
// at the ask of a link's dialled end, which says lines of its own,
// and at a wait's, which no answer moves. Our council 000017: the
// two makers are each written once in the command, so their counts
// stood if they were swapped; which function writes which is held.
#[test]
fn the_guarded_words_maker_that_says_nothing_where_it_read_none_is_written_where_listed() {
    let at = |file: &str, times: usize| (file.to_owned(), times);
    assert_eq!(
        sources_that_write("Guarded::read_by"),
        [at("main.rs", 1), at("share/reached.rs", 1)],
        "a dialled end's ask, and a wait's"
    );
    let command = std::fs::read_to_string(src().join("main.rs")).expect("the command");
    let (asks, ends) = ("\nfn guarded_by(", "\nfn guarded_by_its_node(");
    assert!(
        body_of(&command, asks).contains("Guarded::asked(")
            && body_of(&command, ends).contains("Guarded::read_by("),
        "in the command, the maker that says is a command's and the silent one a dialled end's"
    );
}

// The lead's ruling of 11 December 2026: a sprout names the quest
// its session works at the node's own socket as at a worker's, and
// both tell that session to load it in one sentence, written once.
// Two copies would drift, and a harness reads the words. Counted by
// the letters `with hypha extend` in what runs: a sentence reworded
// past them in a second place moves nothing here.
#[test]
fn the_sentence_that_has_a_session_load_a_quest_is_written_once_in_the_sprouts_own_source() {
    let src = src();
    let written: Vec<(String, usize)> = sources_that_run(&src)
        .into_iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).expect("a source");
            let runs = uncommented(&outside_its_tests(&text));
            let times = runs.matches("with hypha extend").count();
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

// A lead's row of 12 December 2026 and our council 000009: the end
// of a link another machine dialled asks what its node guards again
// each time a node answers its asking. This holds, by letters alone,
// that what such an end keeps is made with its ask once, in the
// command; that it is asked again once, in the link's file of a node
// away, and once more, where its last ask read no answer, in the
// link's keep; that an ask after the first is waited on as a look at
// the node's health is, by the letters of that ask in the command;
// and that an end reads what it keeps now at five places that judge.
// It does not hold that no place of the link judges by a word read
// once and kept, nor that the keep's line is reached each keep.
#[test]
fn what_a_links_end_keeps_of_the_guarded_word_is_made_asked_again_and_read_where_listed() {
    let at = |file: &str, times: usize| (file.to_owned(), times);
    assert_eq!(
        sources_that_write("Kept::asking"),
        [at("main.rs", 1)],
        "made with its ask where the command starts a dialled end"
    );
    assert_eq!(
        sources_that_write(".ask_again()"),
        [at("link/node_away.rs", 1)],
        "asked again where the link hears a node answer its asking"
    );
    assert_eq!(
        sources_that_write(".asks_where_unanswered()"),
        [at("link/mod.rs", 1)],
        "and, where its last ask read no answer, where the link keeps"
    );
    assert_eq!(
        sources_that_write("guarded_by_its_node(&socket, account, HEALTH_WITHIN)"),
        [at("main.rs", 1)],
        "an ask after the first waited on as a look at the node's health is, and not by what \
         was left of the start's wait"
    );
    assert_eq!(
        sources_that_write("guarded.now()"),
        [
            at("link/asks/carries.rs", 1),
            at("link/mod.rs", 3),
            at("node/mod.rs", 1)
        ],
        "read as it is now by these letters, at each judging"
    );
}
