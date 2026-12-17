//! How the log is told of a rule declared in a shape this build
//! doesn't read: in the words written where the machine's own file
//! says it, since whoever wrote it can mend it, and by its shape
//! alone where another machine's node said it, so what a machine
//! says there writes no line of its own making and no more lines
//! than the log tells of any word it doesn't know. There `declared`
//! is noted too ([`crate::heard::misread`]), so the line of the
//! machine that said it names the key.

use serde_json::Value;

/// Whether what is read on this thread is this machine's own to
/// say ([`super::whole`]), and so no word another node said.
fn own() -> bool {
    super::WHOLE.with(|whole| !matches!(*whole.borrow(), super::Whole::Not))
}

/// Says `line` on the log where what is read is this machine's own
/// to say, and nothing where another machine's node said it: that
/// node's own log was told as it read its file.
pub(super) fn of_own(line: std::fmt::Arguments<'_>) {
    if own() {
        crate::lines::say(&line.to_string());
    }
}

/// Tells the log that what is declared as `key` is `word`, which is
/// no list, and is left out.
pub(super) fn no_list(key: &str, word: &Value) {
    if own() {
        said!("what's declared of {key} isn't a list, so it's left out: {word}");
    } else {
        let what = format!("what a machine declares as {key}");
        crate::heard::misread::note("declared");
        crate::facts::misshapen(&what, word, "is left out");
    }
}

/// Tells the log that `rule`, the one at `at` of those declared as
/// `key`, isn't read for `error` and is left out.
pub(super) fn unread(key: &str, at: usize, rule: &Value, error: &serde_json::Error) {
    if own() {
        said!("{key} rule {at} isn't read, so it's left out: {error}");
    } else {
        let what = format!("a rule a machine declares as {key}");
        crate::heard::misread::note("declared");
        crate::facts::misshapen(&what, rule, "is left out");
    }
}

/// Tells the log that the share of its cores a machine lends while
/// it holds sessions is `word`, which is no number from none to one
/// and reads as none said: by its shape alone, a few lines an hour
/// ([`crate::facts::misshapen`]), whoever said it, since a machine's
/// own file is read at each measure of it and a line in its words
/// each time would fill the log. Where another machine's node said
/// it `declared` is noted too ([`crate::heard::misread`]).
pub(super) fn no_share(word: &Value) {
    if !own() {
        crate::heard::misread::note("declared");
    }
    crate::facts::misshapen(
        "the share of its cores a machine lends while it holds sessions",
        word,
        "reads as none said: a share is a number from 0 to 1, and a machine that says none \
         lends all",
    );
}
