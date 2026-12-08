//! `ready` asking `needs` itself. Until 8 December a head whose `needs`
//! line another merge-net had answered, or that no line spoke for, was
//! refused, and its writer told to ask `needs` and merge again: a
//! command this program runs itself, whose answer the next ask of
//! `ready` then read. On 8 December three asks in a row were refused so
//! on one machine, each after main's merge-net was built again, and
//! each cost its writer a turn that changed nothing `ready` weighed.
//!
//! So where no line kept names what the head runs, `ready` asks `needs`
//! of it and reads what was kept again, once in a run of `ready`:
//! whatever reads what was heard, the weighing at the merge
//! (`overlap.rs`) as much as the head's own steps, reads the answer.
//! What `needs` then names still holds the merge until each has passed
//! at the head: only the asking is taken over.
//!
//! `needs` is asked where a passed run is kept for the head or one of
//! its passes (`handed.rs`'s `unasked`), and held to [`WITHIN`] seconds:
//! it answers in a few from what such a run kept, and otherwise
//! evaluates the tree with no limit, which the record alone can't
//! rule out, so one that runs on is stopped. Where it isn't asked, is
//! stopped or can't answer, why is said and what was kept before
//! stands, refused as it was.
//!
//! An answer `ready` fetched itself is one its writer hasn't read. So
//! where `needs` says yes and names no test a pass is held against (a
//! VM test sent through a changed nix-offload, say), `ready` refuses
//! that once, with the answer's words above the refusal; the next ask
//! reads the line as kept, as it did when the writer asked `needs` by
//! hand.

use std::fs::{self, OpenOptions};
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use super::At;
use crate::gated::Heard;
use crate::state::short;

/// How many seconds `needs` asked by `ready` may take: several times
/// what it takes to answer from what a passed run kept, and far under
/// the evaluation it otherwise starts.
const WITHIN: &str = "60";

/// What `ready` hears `needs` by, asking it where it must.
pub struct Ask<'a> {
    /// The head asked of.
    pub commit: &'a str,
    /// What a `needs` line kept here answers of the change, or what its
    /// writer is told where none speaks for it.
    pub kept: &'a dyn Fn() -> Result<Heard, String>,
    /// Why `needs` isn't asked of the commit, where it isn't
    /// (`handed.rs`'s `unasked`).
    pub unasked: &'a dyn Fn() -> Option<String>,
    /// The command that runs this merge-net, or why none does.
    pub run: &'a dyn Fn() -> io::Result<Command>,
    /// Says a line to whoever asked.
    pub say: &'a dyn Fn(&str),
}

/// `program` run so that it is stopped where it isn't done within
/// `seconds`, and killed ten seconds on. Not in the foreground, as
/// `merged.rs` runs nix: `timeout` then takes what it runs into a
/// group of its own and stops the whole group, so the evaluation a
/// `needs` started ends with it. A Ctrl-C at ready's terminal leaves
/// it its limit at most.
fn within(program: &Path, seconds: &str) -> Command {
    let mut held = Command::new("timeout");
    held.args(["-k", "10", seconds]).arg(program);
    held
}

/// What `program` said and noted, asked `needs`, and how it ended. Both
/// are kept in files of this ask's own and read once it has ended:
/// read from a pipe, a program stopped at its limit would hold `ready`
/// for as long as anything it started kept the pipe open.
fn answered(mut program: Command) -> io::Result<(String, String, std::process::ExitStatus)> {
    static ASKS: AtomicUsize = AtomicUsize::new(0);
    let kept = std::env::temp_dir().join(format!(
        "merge-net-needs-{}-{}",
        std::process::id(),
        ASKS.fetch_add(1, Ordering::Relaxed)
    ));
    let (said, noted) = (kept.with_extension("said"), kept.with_extension("noted"));
    // Made new, so a file or a link left at the name is never written.
    let new = |file: &Path| OpenOptions::new().write(true).create_new(true).open(file);
    let ended = new(&said).and_then(|out| {
        program
            .arg("needs")
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(new(&noted)?)
            .status()
    });
    let read = |file: &Path| {
        let text = fs::read(file);
        let _ = fs::remove_file(file);
        text.map(|text| String::from_utf8_lossy(&text).into_owned())
    };
    let (said, noted) = (read(&said), read(&noted));
    // How it couldn't be run is said before a file that then never was.
    let ended = ended?;
    Ok((said?, noted?, ended))
}

/// What `needs` answered of `at`'s head, asked by `ready` where no line
/// kept names what it runs. It is asked once in a run of `ready` for
/// the same head, main and passes: the weighing at the merge and the
/// head's own steps both hear it, and a refusal given to one isn't
/// passed by the line the ask left for the other.
pub fn once(at: &At) -> Result<Heard, String> {
    static HEARD: Mutex<Vec<(String, Result<Heard, String>)>> = Mutex::new(Vec::new());
    let of = format!("{} {} {:?}", at.commit, at.main, at.passes);
    let mut heard = HEARD.lock().unwrap_or_else(PoisonError::into_inner);
    let found = heard.iter().position(|(asked, _)| *asked == of);
    let found = found.unwrap_or_else(|| {
        let now = self::heard(&Ask {
            commit: at.commit,
            kept: &|| at.kept(),
            unasked: &|| unasked(at),
            run: &|| std::env::current_exe().map(|this| within(&this, WITHIN)),
            say: &|line| super::Own::tell(at, line),
        });
        heard.push((of, now));
        heard.len() - 1
    });
    match &heard[found].1 {
        Ok(heard) => Ok(Heard {
            head: heard.head.clone(),
            named: heard.named.clone(),
        }),
        Err(why) => Err(why.clone()),
    }
}

/// Why `needs` isn't asked of `at`'s head: it is asked where a run is
/// kept as passed at the head, or at a commit its checks passed at.
fn unasked(at: &At) -> Option<String> {
    let records: String = at
        .passes
        .iter()
        .chain([&at.commit])
        .map(|at| crate::ready::record(at))
        .collect();
    crate::ready::handed::unasked(
        at.commit,
        crate::git(&["rev-parse", "HEAD"]).is_ok_and(|head| head == at.commit),
        crate::git(&["status", "--porcelain"]).is_ok_and(|status| status.is_empty()),
        &records,
    )
}

/// What `needs` answered of the head `ask` names: what was kept, where
/// that names what the head runs, else what is kept once `ready` has
/// asked `needs` itself. Where it can't ask, why is said and what was
/// kept before is given. Where it asked and still nothing names what
/// the head runs, the refusal says so: its writer isn't told to ask
/// `needs`, which `ready` did a moment before.
pub fn heard(ask: &Ask) -> Result<Heard, String> {
    let before = match (ask.kept)() {
        Ok(heard) if heard.named.is_some() => return Ok(heard),
        before => before,
    };
    let wants = match asked(ask) {
        Ok(wants) => wants,
        Err(why) => {
            (ask.say)(&why);
            return before;
        }
    };
    let name = short(ask.commit);
    let heard = (ask.kept)().map_err(|_| {
        format!(
            "needs, asked of {name} by ready just now, kept no answer that speaks for main's \
             list as it is now (what it said is above): main's list has named more for its \
             files since its base, or its line wasn't kept, so take origin/main in, push, \
             and gate it again"
        )
    })?;
    match &heard.named {
        None => Err(format!(
            "needs, asked of {name} by ready just now, kept a line with no VM tests a pass can \
             be held against: this merge-net can't name what it was built from, or its base \
             isn't origin's main; ask ready there with main's merge-net"
        )),
        Some(named) if wants && named.whole.is_empty() && named.subtests.is_empty() => {
            Err(format!(
                "needs, asked of {name} by ready just now, asks for a step no pass is kept of \
                 (what it said is above): do it, then ask ready again"
            ))
        }
        Some(_) => Ok(heard),
    }
}

/// Ask this merge-net `needs` of the commit checked out, saying each
/// line it answers, since the one line a caller of `ready` keeps is
/// `ready`'s own, and give whether it said yes: that something runs
/// before the merge. Why it wasn't asked, or couldn't answer, is given
/// where so.
fn asked(ask: &Ask) -> Result<bool, String> {
    if let Some(why) = (ask.unasked)() {
        return Err(format!("ready doesn't ask needs itself, as {why}"));
    }
    (ask.say)(&format!(
        "no needs line kept here names, by this merge-net and main's list as it is, what \
         {} runs before it merges, so ready asks needs of it now",
        short(ask.commit)
    ));
    let (said, noted, ended) = (ask.run)()
        .and_then(answered)
        .map_err(|error| format!("ready couldn't ask needs itself: {error}"))?;
    for line in said.lines().chain(noted.lines()) {
        // Its words are said as its words, with nothing in them a
        // terminal would take as an order: what it notes beside its
        // answer can hold text the head's tree wrote.
        let line = line.strip_prefix("merge-net: ").unwrap_or(line);
        if !line.is_empty() {
            (ask.say)(&format!("needs: {}", crate::ready::plainly(line)));
        }
    }
    match ended.code() {
        Some(0) => Ok(said.lines().any(|line| line == "yes:")),
        // What `timeout` ends as where it stopped what it ran.
        Some(124) => Err(
            "needs, asked by ready itself, was stopped: it hadn't answered in the time an \
             answer from what a passed run kept takes, so it was evaluating the tree, and \
             ready speaks by what was heard before"
                .to_owned(),
        ),
        _ => Err(format!(
            "needs, asked by ready itself, couldn't say what this head runs ({ended}), so \
             ready speaks by what was heard before"
        )),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::gated::Named;

    /// A folder of `name`'s own holding a merge-net that keeps what it
    /// is asked and runs `does`. It is read by sh rather than run
    /// itself, so no test writing a program of its own can leave it
    /// busy as it starts.
    fn stand_in(name: &str, does: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("merge-net-asks-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the stand-in's folder");
        let at = folder.display();
        let script = format!("printf '%s\\n' \"$*\" >> '{at}/asked'\n{does}\n");
        fs::write(folder.join("merge-net"), script).expect("the stand-in");
        folder
    }

    /// What the stand-in in `folder` kept of each ask, a line each, or
    /// nothing where it was never asked.
    fn was_asked(folder: &Path) -> String {
        fs::read_to_string(folder.join("asked")).unwrap_or_default()
    }

    /// What was kept of `abc0123`, as each case reads it.
    type Kept = Result<Heard, String>;

    /// A line kept at `abc0123` that names `whole` to run.
    fn naming(whole: &[&str]) -> Heard {
        Heard {
            head: "abc0123".to_owned(),
            named: Some(Named {
                whole: whole.iter().map(|test| (*test).to_owned()).collect(),
                subtests: Vec::new(),
            }),
        }
    }

    /// A line kept at `abc0123` with no names this program can hold.
    fn nameless() -> Heard {
        Heard {
            head: "abc0123".to_owned(),
            named: None,
        }
    }

    /// No line kept that speaks for the head.
    fn unheard() -> Kept {
        Err("needs wasn't asked".to_owned())
    }

    /// What is heard of `abc0123` where what was kept reads as each of
    /// `kept` in turn and `needs` is asked by `run`, unless `unasked`
    /// says why not, with what was said.
    fn hears(
        kept: Vec<Result<Heard, String>>,
        unasked: Option<&str>,
        run: &dyn Fn() -> io::Result<Command>,
    ) -> (Result<Heard, String>, Vec<String>) {
        let said = RefCell::new(Vec::new());
        let kept = RefCell::new(VecDeque::from(kept));
        let heard = heard(&Ask {
            commit: "abc0123",
            kept: &|| {
                let next = kept.borrow_mut().pop_front();
                next.expect("what was kept was read more often than the case gave it")
            },
            unasked: &|| unasked.map(str::to_owned),
            run,
            say: &|line| said.borrow_mut().push(line.to_owned()),
        });
        assert!(
            kept.borrow().is_empty(),
            "what was kept wasn't read as often as the case gave it"
        );
        (heard, said.into_inner())
    }

    /// The stand-in in `folder`, held to a second.
    fn held(folder: &Path) -> Command {
        let mut sh = within(Path::new("sh"), "1");
        sh.arg(folder.join("merge-net"));
        sh
    }

    #[test]
    fn a_line_that_names_what_the_head_runs_has_needs_asked_no_more() {
        let folder = stand_in("named", "echo unasked");
        let (heard, said) = hears(vec![Ok(naming(&["vm-one"]))], None, &|| Ok(held(&folder)));
        assert_eq!(
            heard,
            Ok(naming(&["vm-one"])),
            "a line that names what the head runs isn't what was heard"
        );
        assert!(
            was_asked(&folder).is_empty() && said.is_empty(),
            "needs was asked, or something said, of a head whose line names what it runs: \
             {said:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_line_another_merge_net_answered_has_ready_ask_needs_and_hear_its_answer() {
        // On 8 December three asks in a row were refused here, each
        // after main's merge-net was built again, and each told its
        // writer to ask needs with this one and merge again.
        let folder = stand_in(
            "answers",
            "printf 'yes:\\n  vm-one\\n'; echo 'merge-net: noted' >&2",
        );
        let kept = vec![Ok(nameless()), Ok(naming(&["vm-one"]))];
        let (heard, said) = hears(kept, None, &|| Ok(held(&folder)));
        assert_eq!(
            heard,
            Ok(naming(&["vm-one"])),
            "what was heard isn't the line kept once ready had asked needs"
        );
        assert_eq!(
            was_asked(&folder),
            "needs\n",
            "this program wasn't asked needs once, with no word after it"
        );
        assert!(
            said.first().is_some_and(
                |line| line.contains("ready asks needs of it now") && line.contains("abc0123")
            ),
            "nothing said, before the ask, that ready asks needs and of which commit: {said:?}"
        );
        assert_eq!(
            said.get(1..),
            Some(
                &[
                    "needs: yes:".to_owned(),
                    "needs:   vm-one".to_owned(),
                    "needs: noted".to_owned()
                ][..]
            ),
            "what needs answered, and what it noted beside, wasn't said line for line as its \
             words"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_head_needs_was_never_asked_of_is_asked_by_ready_and_heard_by_its_answer() {
        let folder = stand_in("never", "echo 'no: nothing here needs its VM tests'");
        let kept = vec![unheard(), Ok(naming(&[]))];
        let (heard, _) = hears(kept, None, &|| Ok(held(&folder)));
        assert_eq!(
            heard,
            Ok(naming(&[])),
            "a head needs was never asked of wasn't heard by what ready's own ask kept"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_yes_that_names_no_test_is_refused_once_with_its_words_above() {
        // `needs` asks for more than tests a pass is held against: a VM
        // test sent through a changed nix-offload keeps no name. Asked
        // by hand, its writer read that; asked here, he hasn't yet.
        let folder = stand_in("there", "printf 'yes:\\nsend one VM test through\\n'");
        let kept = vec![unheard(), Ok(naming(&[]))];
        let (heard, said) = hears(kept, None, &|| Ok(held(&folder)));
        let why = heard.expect_err("a yes that names no test passed in the ask that fetched it");
        assert!(
            why.contains("asks for a step no pass is kept of") && why.contains("abc0123"),
            "the refusal doesn't say needs asks for a step, or of which commit: {why}"
        );
        assert!(
            said.iter()
                .any(|line| line == "needs: send one VM test through"),
            "the step needs asks for wasn't said above the refusal: {said:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn an_ask_that_leaves_nothing_speaking_is_refused_without_telling_to_ask_needs() {
        // Main's list has named more for the change's files since: an
        // answer by the head's base doesn't speak for main's list.
        let folder = stand_in("unspoken", "echo 'no: nothing'");
        for after in [unheard(), Ok(nameless())] {
            let (heard, _) = hears(vec![unheard(), after], None, &|| Ok(held(&folder)));
            let why = heard.expect_err("a head no line names anything for was heard");
            assert!(
                why.contains("asked of abc0123 by ready just now")
                    && !why.contains("run merge-net needs")
                    && !why.contains("needs wasn't asked"),
                "the refusal after ready's own ask tells its writer to ask needs, or that it \
                 wasn't asked: {why}"
            );
        }
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn where_needs_isnt_asked_why_is_said_and_what_was_kept_stands() {
        let folder = stand_in("unasked", "echo vm-one");
        for before in [unheard as fn() -> Kept, || Ok(nameless())] {
            let (heard, said) = hears(vec![before()], Some("the tree holds edits"), &|| {
                Ok(held(&folder))
            });
            assert_eq!(
                heard,
                before(),
                "what was kept before doesn't stand where needs isn't asked"
            );
            assert_eq!(
                said,
                ["ready doesn't ask needs itself, as the tree holds edits"],
                "why needs wasn't asked isn't what is said, alone"
            );
        }
        assert!(
            was_asked(&folder).is_empty(),
            "needs was asked where it isn't to be"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_needs_that_fails_is_said_with_how_it_ended_and_its_lines_all_the_same() {
        let folder = stand_in("fails", "echo half; exit 3");
        let (heard, said) = hears(vec![unheard()], None, &|| Ok(held(&folder)));
        assert_eq!(
            heard,
            unheard(),
            "what was kept before doesn't stand where needs failed"
        );
        assert!(
            said.iter().any(|line| line == "needs: half"),
            "what a failing needs printed before it ended wasn't said: {said:?}"
        );
        assert!(
            said.last().is_some_and(
                |why| why.contains("couldn't say what this head runs") && why.contains('3')
            ),
            "a needs that failed isn't said last with how it ended: {said:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_needs_that_runs_on_is_stopped_and_what_was_kept_stands() {
        // A record that reads as a passed run can still leave needs to
        // evaluate the tree, which took 16 minutes on 7 December.
        let folder = stand_in("runs-on", "sleep 30");
        let began = std::time::Instant::now();
        let (heard, said) = hears(vec![Ok(nameless())], None, &|| Ok(held(&folder)));
        assert!(
            began.elapsed().as_secs() < 20,
            "a needs that runs on wasn't stopped at its limit"
        );
        assert_eq!(
            heard,
            Ok(nameless()),
            "what was kept before doesn't stand where needs was stopped"
        );
        assert!(
            said.last().is_some_and(|why| why.contains("was stopped")),
            "a needs stopped at its limit isn't said as stopped: {said:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_program_that_cant_be_run_is_said_and_what_was_kept_stands() {
        let (heard, said) = hears(vec![unheard()], None, &|| {
            Err(io::Error::other("no path names this program"))
        });
        assert_eq!(
            heard,
            unheard(),
            "what was kept before doesn't stand where the program couldn't be run"
        );
        assert_eq!(
            said.last().map(String::as_str),
            Some("ready couldn't ask needs itself: no path names this program"),
            "why the program couldn't be run wasn't said"
        );
    }

    #[test]
    fn what_needs_answers_reaches_no_terminal_with_an_escape() {
        let folder = stand_in(
            "escapes",
            "printf 'a\\033b\\n'; printf 'c\\033d\\n' >&2; exit 1",
        );
        let (_, said) = hears(vec![unheard()], None, &|| Ok(held(&folder)));
        assert!(
            said.iter().any(|line| line == "needs: a b")
                && said.iter().any(|line| line == "needs: c d"),
            "what needs answered or noted was said with its escape: {said:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }
}
