//! `launcher`, the launcher in a terminal: any place, row or drawer the
//! running desktop's launcher holds, printed as text or as JSON, so every
//! integration the launcher has gets a command line with it (docs/design.md,
//! "As deep as the deepest"). It knows nothing a provider knows: it asks the
//! desktop (`qs ipc call launcher show`, launcher/Showing.js), which walks the
//! same rows Return does, and only lays out what comes back.
//!
//!     launcher [show] [--drawers] [--json] [step ...] [-- step ...]
//!
//! Each step is a row's name, in any case, a hyphen for a space, or the
//! start of only one: `launcher show machine disk`. With none it shows
//! home, as a bare `launcher` does. Text is set as the launcher sets a row, in the theme's roles;
//! `--drawers` asks the desktop for each row's drawer too (`launcher
//! drawers` over its IPC, since it builds them only then) and sets them
//! after the rows, and `--json` prints the desktop's answer as it came,
//! a character the kit keeps from a terminal written as its JSON escape.
//!
//!     launcher do step ... [--yes] [-- words]
//!
//! `do` does what a row's Return does, or any act a place offers among
//! its rows, as the launcher's `:` offers it (Launcher.qml's
//! doneFromTerminal). One the launcher would ask about first, or that
//! ends something, asks its question on the terminal, y doing it; with
//! no terminal to answer on, it's done only with `--yes`. The y does the
//! row asked about, by its steady ids, never another its names now find.
//! An act that asks for words takes them after `--`. A blank step names
//! no row, so it's refused. It prints nothing once it's done.
//!
//!     launcher find [--json] word ...
//!
//! `find` prints what typing the words at the top of the launcher finds,
//! in the list's order, with the launcher left shut (Launcher.qml's
//! foundToTerminal): every place and thing they find by the search's own
//! rule, and each collection's best. Never an answer made of the words,
//! as a sum is, a spot a level inside a thing, what's found by meaning,
//! what the first row lists under it, nor the row that ends a search,
//! which only an open list makes, and nothing a place withholds from a
//! walk from outside, as Passwords does. No answer is asked for, so a
//! place the words name is listed even where the open list gives it way
//! to their answer. A row's `id` in `--json` is the row's own, which
//! `show` and `do` walk only for a row at home, as they walk from there.
//! It asks again for a few seconds while a collection's answer is
//! coming. An option it doesn't take is refused, so a word starting with
//! a hyphen goes after `--`. The launcher open, nothing is asked of it, since asking would
//! search its list again under the cursor: it waits those seconds for it
//! to shut, then exits 75, not now. A collection that still hasn't
//! answered by then is named on stderr beside what was found, or,
//! nothing found, it exits 75 too, never as a miss: the desktop is there
//! and the same words asked again may find rows, which 69 never says.
//! Finding nothing, it exits 66.
//!
//! For the shell: `launcher completion zsh` writes zsh's completion, and
//! `launcher names [step ...]` the rows a place holds as it offers them.
//!
//! Where it's installed (../home.nix) says what it asks, how it inks and
//! its words: `LAUNCHER_QS`, Quickshell's `qs`; `LAUNCHER_WORDS`, the
//! launcher's words.json, whose `terminal` section holds what it says of
//! its own. It inks with the terminal kit's pen, from the account's theme
//! (look.rs). Its help, its failures and its exits take the terminal kit's
//! shape (asked.rs's `help()`), `--json` among the kit's flags: a step that names
//! nothing exits 66; a desktop that doesn't answer 69; an act asked
//! about and answered no, or with no terminal to ask on and no `--yes`,
//! or a place the launcher didn't get into, as Passwords refuses a walk
//! from outside, or an act the desktop refused as it ran it, as a yes to a
//! secret ask without Joel's own key press, 77; an act whose daemon had
//! no answer to give 69 too; an act the desktop failed at 1; an answer it
//! doesn't know, never done, 70.

mod asked;
mod asking;
mod layout;
mod look;
mod names;
mod words;

use std::env;
use std::io::{self, BufRead, IsTerminal, Write};
use std::process::ExitCode;

use serde_json::Value;
use terminal_kit::{Exit, Failure};

use crate::asked::{Asked, asked, help};
use crate::asking::Answer;
use crate::layout::Room;
use crate::look::Look;
use crate::words::Words;

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        let words = Words::read(env::var_os("LAUNCHER_WORDS").as_deref());
        let look = Look::new(
            context.out.clone(),
            terminal_kit::ink::theme(&context.environment).as_ref(),
        );
        run(
            asked(&context.args),
            context.format().is_json(),
            &words,
            &look,
        )
    })
}

/// Asked wrongly, in the launcher's words, pointing at the help.
fn misused(said: String) -> Failure {
    Failure::new(Exit::Usage, said).try_this("launcher --help")
}

/// Does what was asked: shows, as JSON where `json` says, or does.
fn run(asked: Asked, json: bool, words: &Words, look: &Look) -> Result<(), Failure> {
    match asked {
        Asked::Unknown(what) => Err(misused(words.unknown(&what))),
        Asked::NoShell => Err(misused(words.no_shell())),
        Asked::Completion => {
            print!("{}", names::completion(words));
            Ok(())
        }
        Asked::Do {
            steps,
            words: said,
            yes,
        } => {
            if steps.is_empty() {
                return Err(misused(words.nothing_to_do()));
            }
            if steps.iter().any(|one| one.trim().is_empty()) {
                return Err(Failure::new(Exit::Usage, words.blank_step()));
            }
            done(&qs(), &steps, &said, yes, words)
        }
        Asked::Find { words: typed } => {
            let shown = found(&qs(), &typed, words)?;
            // Said beside the rows, on stderr, so a list that may be short
            // never reads as whole and a script's stdout holds rows alone.
            if let Some(said) = awaited(&shown, &typed, words) {
                let _ = writeln!(io::stderr(), "{said}");
            }
            let out = if json {
                json_printed(&shown)
            } else {
                layout::shown(&shown, look, Room::of_stdout(), words, false)
            };
            // A pipe closed early, as `| head` does, isn't a failure.
            let _ = io::stdout().write_all(out.as_bytes());
            Ok(())
        }
        // Completion wants only names, so it doesn't wait for figures.
        Asked::Names { steps } => {
            let shown = ask(&steps, Ask::Names, words)?;
            print!("{}", names::for_zsh(&shown));
            Ok(())
        }
        Asked::Show { steps, drawers } => {
            let shown = ask(&steps, Ask::Settled { drawers }, words)?;
            let out = if json {
                json_printed(&shown)
            } else {
                layout::shown(&shown, look, Room::of_stdout(), words, drawers)
            };
            // A pipe closed early, as `| head` does, isn't a failure.
            let _ = io::stdout().write_all(out.as_bytes());
            Ok(())
        }
    }
}

/// What typing the words at the top of the launcher finds, as the desktop
/// says it, shaped as a place's rows; or how to exit where none were
/// given, since qs takes no empty argument, or they found nothing, said
/// back so a script reads a miss by its exit and never by an empty list.
fn found(qs: &str, typed: &str, words: &Words) -> Result<Value, Failure> {
    if typed.trim().is_empty() {
        return Err(misused(words.nothing_to_find()));
    }
    let shown = heard(asking::found(qs, typed), words)?;
    // Still open once it was waited for, the launcher was asked nothing,
    // which is no miss: the words may find rows once it's shut.
    if shown.get("open").and_then(Value::as_bool) == Some(true) {
        return Err(Failure::new(Exit::TryAgain, words.launcher_open()));
    }
    // Only an answer listing rows says what was found: one this program
    // doesn't know, as a failure's or a newer desktop's word, read as no
    // rows would tell a script nothing waits where the desktop said no
    // such thing, as `done` reads only a done as done.
    let Some(rows) = shown.get("rows").and_then(Value::as_array) else {
        return Err(Failure::new(Exit::Bug, words.strange_found()));
    };
    // Nothing found while a collection's answer still hadn't come is no
    // miss either: its rows may be the ones the words find.
    if rows.is_empty() {
        return Err(match awaited(&shown, typed, words) {
            Some(said) => Failure::new(Exit::TryAgain, said),
            None => Failure::new(Exit::NotFound, words.unfound(typed)),
        });
    }
    Ok(shown)
}

/// What to say of the collections whose answer hadn't come once `find`
/// had waited for it (the desktop's `awaits`), or nothing where each had.
/// Its names are the desktop's and its words are argv's, so it's said on
/// one line by the kit's own rule for words from outside, as a failure's
/// are: nothing that moves a terminal's cursor or turns a run of text
/// about reaches it, on the note beside the rows as on the exit's line.
fn awaited(shown: &Value, typed: &str, words: &Words) -> Option<String> {
    let names = asking::strings(shown.get("awaits"));
    (!names.is_empty())
        .then(|| terminal_kit::layout::spaced(&words.find_awaits(&names.join(", "), typed)))
}

/// What `--json` prints: the desktop's answer as serde writes it, with each
/// character the kit keeps from a terminal, or turns to a space, written as
/// its JSON escape, which a program reads as the same string. serde escapes
/// only U+0000 to U+001F, so the one-character CSI (U+009B), DEL or a mark
/// that turns a run of text about, in a name from outside as a notice's
/// summary is, reached the terminal as it came (council 000010 over #8548).
/// Only a string holds one: what lays the JSON out is spaces and line
/// breaks, which are left.
fn json_printed(shown: &Value) -> String {
    use std::fmt::Write as _;
    let written = serde_json::to_string_pretty(shown).unwrap_or_default();
    let mut out = String::with_capacity(written.len() + 1);
    let (mut bytes, mut units) = ([0u8; 4], [0u16; 2]);
    for c in written.chars() {
        let one: &str = c.encode_utf8(&mut bytes);
        let kept = c == '\u{7f}' || (!c.is_ascii() && terminal_kit::layout::one_line(one) != one);
        if kept {
            for unit in c.encode_utf16(&mut units) {
                // Writing to a String can't fail.
                let _ = write!(out, "\\u{unit:04x}");
            }
        } else {
            out.push(c);
        }
    }
    out.push('\n');
    out
}

/// Does what the steps name: asked once unsure, and where the desktop asks
/// first, its question put on the terminal, y asking again, sure; with
/// nothing to answer on, refused but for `--yes`, which was sure from the
/// start. Once asked, it's the row asked about that's done, by the
/// steady ids the desktop gave with its question, so rows moving between
/// the question and the y can't put another in its place.
fn done(qs: &str, steps: &[String], said: &str, yes: bool, words: &Words) -> Result<(), Failure> {
    // A row its provider's daemon makes, as Power's Charge Limit, is there
    // only once the provider is seen, and with the launcher closed only a
    // terminal's show sees it (Launcher.qml's terminalSees). So the place
    // the act is in is shown first, settled as `show` is, and the act
    // walks rows already read.
    if let Some((_, place)) = steps.split_last()
        && !place.is_empty()
    {
        let _ = asking::settled(qs, place, false);
    }
    let mut sure = yes;
    let mut path = Vec::new();
    loop {
        let answer = heard(asking::doing(qs, steps, &path, said, sure), words)?;
        let text = |key: &str| answer.get(key).and_then(Value::as_str).map(str::to_string);
        if let Some(question) = text("asks") {
            if sure {
                // The desktop asking again once told it's sure is its own
                // failure, never a second ask.
                return Err(Failure::new(Exit::Bug, question));
            }
            if !(io::stdin().is_terminal() && io::stderr().is_terminal()) {
                return Err(Failure::new(Exit::Refused, words.unsure(&question)));
            }
            if !answered_yes(
                &words.asks(&question),
                &mut io::stdin().lock(),
                &mut io::stderr(),
            ) {
                return Err(Failure::new(Exit::Refused, words.answered_no(&question)));
            }
            path = asking::strings(answer.get("path"));
            sure = true;
            continue;
        }
        if answer.get("nothing").and_then(Value::as_bool) == Some(true) {
            return Err(misused(words.nothing_to_do()));
        }
        if let Some(ask) = text("takes") {
            let names = asking::strings(answer.get("in"));
            let name = names.last().map_or("", String::as_str);
            return Err(Failure::new(Exit::Usage, words.takes(name, &ask)));
        }
        if answer.get("unopened").and_then(Value::as_bool) == Some(true) {
            let names = asking::strings(answer.get("in"));
            let name = names.last().map_or("", String::as_str);
            return Err(Failure::new(Exit::Refused, words.unopened(name)));
        }
        // An act the desktop refused as it ran it, as a yes to a secret ask
        // it withholds, refused again however often it's asked; or one whose
        // daemon had no answer, which may yet have been done, since an ask
        // sent and never answered is told so as well as one never sent: it
        // says to see where the row stands before asking again. Each names
        // the whole path walked, since the act is often a verb, as Yes, said
        // alone (5GLTPH, 2026-11-16).
        let walked = || asking::strings(answer.get("in")).join(layout::CRUMB);
        if let Some(why) = text("refused") {
            return Err(Failure::new(Exit::Refused, words.refused(&walked(), &why)));
        }
        if let Some(why) = text("unavailable") {
            let said = words.unanswered(&walked(), &why);
            return Err(Failure::new(Exit::Unavailable, said));
        }
        if answer.get("failed").and_then(Value::as_bool) == Some(true) {
            let name = steps.last().map_or("", String::as_str);
            return Err(Failure::new(Exit::Failed, words.failed(name)));
        }
        // Only an answer saying done is done: one this program doesn't know,
        // as a refusal the desktop learnt to give before this did, exited 0
        // as done, which is how a withheld walk was said done. Whether such
        // an act ran isn't known, so it's said so, as from a desktop and a
        // launcher of different switches.
        if answer.get("done").and_then(Value::as_bool) == Some(true) {
            return Ok(());
        }
        return Err(Failure::new(Exit::Bug, words.strange()).because(answer.to_string()));
    }
}

/// Puts the launcher's question where it's answered, as its line does,
/// and whether the line read back was y; nothing read, as at the end of
/// what's given, is no.
fn answered_yes(question: &str, input: &mut impl BufRead, out: &mut impl Write) -> bool {
    let _ = write!(out, "{question} ");
    let _ = out.flush();
    let mut line = String::new();
    match input.read_line(&mut line) {
        Ok(0) | Err(_) => false,
        Ok(_) => is_yes(&line),
    }
}

/// Whether a line typed back says yes: y alone, so neither " Y " nor
/// "yes" does it.
fn is_yes(line: &str) -> bool {
    let typed = line.strip_suffix('\n').unwrap_or(line);
    typed.strip_suffix('\r').unwrap_or(typed) == "y"
}

/// How a place is asked: for its names alone, or settled, with every
/// row's drawer where `drawers` says.
#[derive(Clone, Copy)]
enum Ask {
    Names,
    Settled { drawers: bool },
}

/// What the desktop shows at the steps, or how to exit, said on stderr,
/// where a step names nothing or the desktop doesn't answer.
fn ask(steps: &[String], how: Ask, words: &Words) -> Result<Value, Failure> {
    let qs = qs();
    let answer = match how {
        Ask::Names => asking::names(&qs, steps),
        Ask::Settled { drawers } => asking::settled(&qs, steps, drawers),
    };
    heard(answer, words)
}

/// The qs that asks the desktop: Quickshell's, or a stand-in's in a check.
fn qs() -> String {
    env::var("LAUNCHER_QS").unwrap_or_else(|_| "qs".to_string())
}

/// What the desktop answered, or how to exit, said on stderr, where a step
/// names nothing or the desktop doesn't answer.
fn heard(answer: Result<Answer, String>, words: &Words) -> Result<Value, Failure> {
    match answer {
        Ok(Answer::Shown(shown)) => Ok(shown),
        Ok(Answer::Missing {
            step, near, within, ..
        }) => Err(Failure::new(
            Exit::NotFound,
            words.missing(&step, &within, &near),
        )),
        Err(why) => {
            let failure = Failure::new(Exit::Unavailable, words.silent());
            Err(if why.is_empty() {
                failure
            } else {
                failure.because(why)
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(of: &[&str]) -> Vec<String> {
        of.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn a_do_the_desktop_failed_at_exits_failed() {
        let said = Words::from_value(&serde_json::json!({"terminal": {
            "failed": "{name} not done \u{b7} the desktop failed at it"}}));
        assert_eq!(
            done(
                &asking::stand_in::qs("failed"),
                &words(&["Reboot"]),
                "",
                true,
                &said
            )
            .map_err(|failure| failure.exit),
            Err(Exit::Failed)
        );
    }

    #[test]
    fn an_act_the_desktop_withheld_exits_refused_saying_why() {
        let said = Words::from_value(&serde_json::json!({"terminal": {
            "refused": "{name} not done \u{b7} {why}"}}));
        // Typed as an agent types them, so the path said is the desktop's.
        let failure = done(
            &asking::stand_in::qs("refused"),
            &words(&["asks", "kil", "y"]),
            "",
            true,
            &said,
        )
        .expect_err("a withheld act isn't done");
        assert_eq!(failure.exit, Exit::Refused);
        assert_eq!(
            failure.what,
            "Asks \u{203a} Kiln \u{203a} Yes not done \u{b7} not without your own key press"
        );
    }

    #[test]
    fn an_act_whose_daemon_had_no_answer_exits_unavailable_saying_ask_again() {
        let said = Words::from_value(&serde_json::json!({"terminal": {
            "refused": "{name} not done \u{b7} {why}",
            "unanswered": "{name} not done \u{b7} {why} \u{b7} ask again"}}));
        let failure = done(
            &asking::stand_in::qs("unavailable"),
            &words(&["net", "whim", "join"]),
            "",
            true,
            &said,
        )
        .expect_err("an act nothing answered isn't done");
        assert_eq!(failure.exit, Exit::Unavailable);
        assert_eq!(
            failure.what,
            "Network \u{203a} Whimbrel \u{203a} Join not done \u{b7} no answer \u{b7} ask again"
        );
    }

    #[test]
    fn only_an_answer_saying_done_is_done() {
        let said = Words::from_value(&serde_json::json!({"terminal": {
            "strange": "an answer launcher doesn't know"}}));
        assert_eq!(
            done(
                &asking::stand_in::qs("done"),
                &words(&["programs", "godwit"]),
                "",
                true,
                &said
            )
            .map_err(|failure| failure.exit),
            Ok(())
        );
        let failure = done(
            &asking::stand_in::qs("strange"),
            &words(&["asks"]),
            "",
            true,
            &said,
        )
        .expect_err("an answer it doesn't know is never done");
        assert_eq!(failure.exit, Exit::Bug);
        assert_eq!(failure.what, "an answer launcher doesn't know");
        assert!(
            failure.why.is_some_and(|why| why.contains("withheld")),
            "the answer itself should be said, for whoever reads why"
        );
    }

    #[test]
    fn a_place_that_wouldnt_open_exits_apart_from_one_done() {
        let said = Words::from_value(&serde_json::json!({"terminal": {
            "unopened": "{name} won't open from a terminal"}}));
        assert_eq!(
            done(
                &asking::stand_in::qs("unopened"),
                &words(&["Passwords"]),
                "",
                false,
                &said
            )
            .map_err(|failure| failure.exit),
            Err(Exit::Refused)
        );
        assert_eq!(
            said.unopened("Passwords"),
            "Passwords won't open from a terminal"
        );
    }

    #[test]
    fn what_the_words_find_is_given_and_a_miss_is_an_exit_of_its_own() {
        let said = Words::from_value(&serde_json::json!({"terminal": {
            "unfound": "typing {words} finds nothing",
            "nothingToFind": "launcher find needs words to type"}}));
        let rows = found(&asking::stand_in::qs("found"), "reviews", &said)
            .expect("the stand-in found a row");
        assert_eq!(
            rows.pointer("/rows/0/name").and_then(Value::as_str),
            Some("Review asked on jsama/tern#12")
        );
        let missed = found(&asking::stand_in::qs("read"), "reviews", &said)
            .expect_err("words that find nothing are a miss");
        assert_eq!(missed.exit, Exit::NotFound);
        assert_eq!(missed.what, "typing reviews finds nothing");
        let none = found(&asking::stand_in::qs("found"), " ", &said)
            .expect_err("no words are nothing to type");
        assert_eq!(none.exit, Exit::Usage);
        assert_eq!(none.what, "launcher find needs words to type");
    }

    #[test]
    fn find_asks_qs_for_what_its_words_find_each_as_typed() {
        let said = Words::from_value(&serde_json::json!({"terminal": {}}));
        found(&asking::stand_in::qs("found-asked"), "-5 tern", &said)
            .expect("the stand-in found a row");
        assert_eq!(
            asking::stand_in::asked("found-asked"),
            "ipc|call|--|launcher|found|-5 tern|"
        );
    }

    #[test]
    fn an_open_launcher_or_an_odd_answer_is_never_said_as_a_miss() {
        let said = Words::from_value(&serde_json::json!({"terminal": {
            "launcherOpen": "the launcher is open",
            "strangeFound": "an answer it doesn't know"}}));
        let open = found(&asking::stand_in::qs("found-open"), "reviews", &said)
            .expect_err("an open launcher was asked nothing");
        assert_eq!(open.exit, Exit::TryAgain);
        assert_eq!(open.what, "the launcher is open");
        for odd in ["failed", "strange"] {
            let strange = found(&asking::stand_in::qs(odd), "reviews", &said)
                .expect_err("an answer with no rows says nothing was found");
            assert_eq!(strange.exit, Exit::Bug, "{odd}");
            assert_eq!(strange.what, "an answer it doesn't know", "{odd}");
        }
    }

    #[test]
    fn an_answer_still_coming_is_said_and_is_no_miss() {
        let said = Words::from_value(&serde_json::json!({"terminal": {
            "findAwaits": "{names} hadn't answered yet \u{b7} typing {words} may find more"}}));
        let awaiting = found(&asking::stand_in::qs("found-awaiting"), "tada", &said)
            .expect_err("nothing found with an answer still coming is no list");
        assert_eq!(awaiting.exit, Exit::TryAgain);
        assert_eq!(
            awaiting.what,
            "Emoji, Quests hadn't answered yet \u{b7} typing tada may find more"
        );
        let short = found(&asking::stand_in::qs("found-short"), "tada", &said)
            .expect("the stand-in found a row");
        assert_eq!(
            awaited(&short, "tada", &said).as_deref(),
            Some("Emoji hadn't answered yet \u{b7} typing tada may find more")
        );
        let whole =
            found(&asking::stand_in::qs("found"), "reviews", &said).expect("it found a row");
        assert_eq!(awaited(&whole, "reviews", &said), None);
    }

    #[test]
    fn what_is_said_of_an_answer_coming_holds_nothing_that_moves_a_terminal() {
        let said = Words::from_value(&serde_json::json!({"terminal": {
            "findAwaits": "{names} hadn't answered yet \u{b7} typing {words} may find more"}}));
        // A collection's title from a machine's config, and argv: an
        // escape, a C1 control, a mark turning the text about, a break.
        let shown = serde_json::json!({"awaits": ["Emo\u{1b}[2Jji", "Qu\u{9b}ests\nNotices"],
            "rows": []});
        assert_eq!(
            awaited(&shown, "ta\u{202e}da\tnow", &said).as_deref(),
            Some(
                "Emo[2Jji, Quests Notices hadn't answered yet \u{b7} typing tada now may find more"
            )
        );
    }

    #[test]
    fn only_y_is_yes() {
        assert!(is_yes("y\n"));
        assert!(is_yes("y\r\n"));
        assert!(is_yes("y"));
        assert!(!is_yes(" Y \n"));
        assert!(!is_yes("Y\n"));
        assert!(!is_yes(" y\n"));
        assert!(!is_yes("yes please\n"));
        assert!(!is_yes("n\n"));
        assert!(!is_yes(""));
    }

    /// What answering the question with this gives, and what was put before it.
    fn answering(typed: &str) -> (bool, String) {
        let mut out = Vec::new();
        let yes = answered_yes(
            "Close Kestrel Notes? (y/n)",
            &mut io::Cursor::new(typed),
            &mut out,
        );
        (yes, String::from_utf8(out).unwrap_or_default())
    }

    #[test]
    fn the_question_is_put_and_only_a_y_does_it() {
        assert_eq!(
            answering("y\n"),
            (true, "Close Kestrel Notes? (y/n) ".to_string())
        );
        assert!(!answering("n\n").0);
        assert!(!answering(" Y \n").0);
        // The end of what's given, as </dev/null is, before any answer.
        assert!(!answering("").0);
    }

    #[test]
    fn json_writes_what_the_kit_keeps_from_a_terminal_as_escapes() {
        // The one-character CSI, DEL, a direction override, a next-line and
        // a language tag past the BMP, among letters that stay as they are.
        let shown = serde_json::json!({
            "name": "a\u{9b}31m\u{7f}b\u{202e}c\u{85}d\u{e0001} \u{e9}\u{1f600}"
        });
        let printed = json_printed(&shown);
        assert_eq!(
            printed,
            "{\n  \"name\": \"a\\u009b31m\\u007fb\\u202ec\\u0085d\\udb40\\udc01 \
             \u{e9}\u{1f600}\"\n}\n"
        );
        assert_eq!(serde_json::from_str::<Value>(&printed).ok(), Some(shown));
    }
}
