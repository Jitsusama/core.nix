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
//! at the head: only the asking is taken over. A line whose names are
//! patterns, kept before the head's gate passed, is asked again the
//! same way, since no pass is ever held against a pattern.
//!
//! `needs` is asked of the commit checked out, in a tree with no edits,
//! and told that `ready` asks (`gated.rs`'s `ASKED_BY_READY`). So told,
//! it answers from what a passed run kept, or ends saying it can't: it
//! never evaluates the tree, which took 16 minutes on 7 December. It is
//! held to [`WITHIN`] seconds all the same, so nothing it does holds a
//! refusal `ready` gives at once. Where it isn't asked, is stopped or
//! can't answer, why is said and what was kept before stands, refused
//! as it was.
//!
//! An answer `ready` fetched itself is one its writer hasn't read, and
//! a merge asked through `ready` follows its yes at once. So where the
//! line `ready`'s ask kept names a step no pass is held against (a VM
//! test sent through a changed nix-offload), `ready` refuses, naming
//! the step, until a `needs` its writer asks by hand, of the program
//! the refusal names, keeps a line of his own, as he had to before
//! `ready` asked for him. Nothing is kept of the refusal itself, so
//! asking `ready` again doesn't pass it.

use std::fs::{self, DirBuilder, File};
use std::io;
use std::os::unix::fs::DirBuilderExt as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use super::At;
use crate::gated::{ASKED_BY_READY, Heard};
use crate::state::short;

/// How many seconds `needs` asked by `ready` may take: several times
/// what it takes to answer from what a passed run kept.
const WITHIN: &str = "60";

/// What `ready` hears `needs` by, asking it where it must.
pub struct Ask<'a> {
    /// The head asked of.
    pub commit: &'a str,
    /// What a `needs` line kept here answers of the change, or what its
    /// writer is told where none speaks for it.
    pub kept: &'a dyn Fn() -> Result<Heard, String>,
    /// Why `needs` isn't asked of the commit, where it isn't.
    pub unasked: &'a dyn Fn() -> Option<String>,
    /// The areas the line heard at a commit asked a VM test be sent
    /// through, where `ready` asked that `needs` and its writer none
    /// since (`gated.rs`'s `unread_at`).
    pub unread: &'a dyn Fn(&str) -> Vec<String>,
    /// The command that runs this merge-net, or why none does.
    pub run: &'a dyn Fn() -> io::Result<Command>,
    /// Says a line to whoever asked.
    pub say: &'a dyn Fn(&str),
}

/// `program` run so that it is stopped where it isn't done within
/// `seconds`, and killed ten seconds on. Not in the foreground, as
/// `merged.rs` runs nix: `timeout` then takes what it runs into a
/// group of its own and stops the whole group, so whatever a `needs`
/// started ends with it. A Ctrl-C at ready's terminal leaves it its
/// limit at most.
fn within(program: &Path, seconds: &str) -> Command {
    let mut held = Command::new("timeout");
    held.args(["-k", "10", seconds]).arg(program);
    held
}

/// What `program` said and noted, asked `needs`, and how it ended, by
/// [`answered_in`] a folder named for this process, this ask and this
/// instant: one a `ready` that ended mid-ask left behind is never the
/// name of a later ask's, and nobody can make the name ahead of it.
fn answered(program: Command) -> io::Result<(String, String, ExitStatus)> {
    static ASKS: AtomicUsize = AtomicUsize::new(0);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let folder = std::env::temp_dir().join(format!(
        "merge-net-needs-{}-{}-{}",
        std::process::id(),
        ASKS.fetch_add(1, Ordering::Relaxed),
        now.map_or(0, |now| now.as_nanos())
    ));
    answered_in(&folder, program)
}

/// What `program` said and noted, asked `needs` and told `ready` asks,
/// and how it ended. Both are kept in files and read once it has
/// ended: read from a pipe, a program stopped at its limit would hold
/// `ready` for as long as anything it started kept the pipe open. The
/// files sit in `folder`, which this ask makes, its account's alone,
/// and removes: where something is already at the name, the ask fails
/// naming it, and nothing there is written, read or removed.
fn answered_in(folder: &Path, mut program: Command) -> io::Result<(String, String, ExitStatus)> {
    DirBuilder::new()
        .mode(0o700)
        .create(folder)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", folder.display())))?;
    let (said, noted) = (folder.join("said"), folder.join("noted"));
    let named = program.get_program().to_string_lossy().into_owned();
    let ended = File::create(&said).and_then(|out| {
        program
            .arg("needs")
            .env(ASKED_BY_READY, "1")
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(File::create(&noted)?)
            .status()
            // `timeout`, where it isn't on PATH, is named as what wasn't found.
            .map_err(|error| io::Error::new(error.kind(), format!("{named}: {error}")))
    });
    let read = |file: &Path| fs::read(file).map(|text| String::from_utf8_lossy(&text).into_owned());
    let (said, noted) = (read(&said), read(&noted));
    let _ = fs::remove_dir_all(folder);
    // How it couldn't be run is said before a file that then never was.
    let ended = ended?;
    Ok((said?, noted?, ended))
}

/// What each hearing in a run of `ready` came to, by what it was of.
type Memo = Mutex<Vec<(String, Result<Heard, String>)>>;

/// What `needs` answered of `at`'s head, asked by `ready` where no line
/// kept names what it runs. It is asked once in a run of `ready` for
/// the same head, main and passes: the weighing at the merge and the
/// head's own steps both hear it, and a refusal given to one isn't
/// passed by the line the ask left for the other.
pub fn once(at: &At) -> Result<Heard, String> {
    static HEARD: Memo = Mutex::new(Vec::new());
    let of = format!("{} {} {:?}", at.commit, at.main, at.passes);
    remembered(&HEARD, of, || {
        heard(&Ask {
            commit: at.commit,
            kept: &|| at.kept(),
            unasked: &|| unasked(at),
            unread: &|head| at.unread(head),
            run: &|| std::env::current_exe().map(|this| within(&this, WITHIN)),
            say: &|line| super::Own::tell(at, line),
        })
    })
}

/// What `hear` came to the first time it was asked `of` this in `memo`,
/// and that again each time after, `hear` run no more.
fn remembered(
    memo: &Memo,
    of: String,
    hear: impl FnOnce() -> Result<Heard, String>,
) -> Result<Heard, String> {
    let mut heard = memo.lock().unwrap_or_else(PoisonError::into_inner);
    let found = heard.iter().position(|(asked, _)| *asked == of);
    let found = found.unwrap_or_else(|| {
        heard.push((of, hear()));
        heard.len() - 1
    });
    heard[found].1.clone()
}

/// Why `needs` isn't asked of `at`'s head, or nothing where it is.
/// `needs` speaks of the commit checked out, and keeps its names only
/// for a tree with no edits: asked elsewhere it would keep an answer
/// with no names over one that has them.
fn unasked(at: &At) -> Option<String> {
    if !crate::git(&["rev-parse", "HEAD"]).is_ok_and(|head| head == at.commit) {
        return Some(format!(
            "{} isn't the commit checked out, which is the one needs speaks of",
            short(at.commit)
        ));
    }
    let clean = crate::git(&["status", "--porcelain"]).is_ok_and(|status| status.is_empty());
    (!clean).then(|| {
        "the tree holds edits or files of its own, which no run at the commit saw, and needs \
         keeps no names for such a tree"
            .to_owned()
    })
}

/// What `needs` answered of the head `ask` names: what was kept, where
/// that names what the head runs, else what is kept once `ready` has
/// asked `needs` itself. Where it can't ask, why is said and what was
/// kept before is given. Where it asked and still nothing names what
/// the head runs, the refusal says so: its writer isn't told to ask
/// `needs`, which `ready` did a moment before. Either way a step
/// `ready`'s own ask left unread is refused by name ([`read`]).
pub fn heard(ask: &Ask) -> Result<Heard, String> {
    let before = match (ask.kept)() {
        Ok(heard) if holds(&heard) => return read(ask, heard),
        before => before,
    };
    if let Err(why) = asked(ask) {
        (ask.say)(&why);
        return before;
    }
    let name = short(ask.commit);
    let heard = (ask.kept)().map_err(|_| {
        format!(
            "needs, asked of {name} by ready just now, kept no answer that speaks for main's \
             list as it is now (what it said is above): main's list has named more for its \
             files since its base, or its line wasn't kept, so take origin/main in, push, \
             and gate it again"
        )
    })?;
    if heard.named.is_none() {
        return Err(format!(
            "needs, asked of {name} by ready just now, kept a line with no VM tests a pass can \
             be held against: this merge-net can't name what it was built from, or its base \
             isn't origin's main; ask ready there with main's merge-net"
        ));
    }
    read(ask, heard)
}

/// Whether `heard` names what a pass can be held against: names this
/// program reads, none of them a pattern, which a `needs` asked before
/// its gate passed keeps where no list of the checks is found.
fn holds(heard: &Heard) -> bool {
    heard.named.as_ref().is_some_and(|named| {
        let mut names = named.whole.iter().chain(&named.subtests);
        !names.any(|test| test.contains('*'))
    })
}

/// `heard`, where its line names no step its writer has yet to read,
/// and otherwise the refusal that names the step. The line says it, not
/// this ask, so the same is refused however often `ready` is asked,
/// until a `needs` asked by hand keeps a line of its own. The program
/// to ask is named whole: where `ready` was handed to main's
/// merge-net, the one first on PATH keeps a line this one doesn't read.
fn read(ask: &Ask, heard: Heard) -> Result<Heard, String> {
    let there = (ask.unread)(&heard.head);
    if there.is_empty() {
        return Ok(heard);
    }
    let this = std::env::current_exe().map_or_else(
        |_| "merge-net".to_owned(),
        |this| this.display().to_string(),
    );
    Err(format!(
        "needs, asked of {} by ready itself, asks for a step no pass is kept of: send one VM \
         test through the changed {}, end to end (run one VM test's subtests with \
         run-subtests --there, with the change's own build of it first on PATH); do that, \
         then run needs there yourself, as {this} needs (this merge-net, which the one on \
         PATH may not be), which keeps that you read it, and ask ready again",
        short(&heard.head),
        crate::ready::plainly(&there.join(" and "))
    ))
}

/// Ask this merge-net `needs` of the commit checked out, saying each
/// line it answers, since the one line a caller of `ready` keeps is
/// `ready`'s own. Why it wasn't asked, or couldn't answer, is given
/// where so.
fn asked(ask: &Ask) -> Result<(), String> {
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
    match (ended.code(), ended.signal()) {
        (Some(0), _) => Ok(()),
        // What `timeout` ends as where it stopped what it ran, and
        // where it had to kill it ten seconds on: by the kill itself,
        // sent to its whole group, or as 137 where it outlived that.
        (Some(124 | 137), _) | (_, Some(9)) => Err(format!(
            "needs, asked by ready itself, was stopped or killed ({ended}): ready stops one \
             that hasn't answered within {WITHIN} seconds, and speaks by what was heard before"
        )),
        _ => Err(format!(
            "needs, asked by ready itself, couldn't say what this head runs ({ended}), so \
             ready speaks by what was heard before"
        )),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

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
    /// `kept` in turn, its line leaves the steps `unread`, and `needs`
    /// is asked by `run`, unless `unasked` says why not, with what was
    /// said.
    fn hears_past(
        kept: Vec<Kept>,
        unasked: Option<&str>,
        unread: &[&str],
        run: &dyn Fn() -> io::Result<Command>,
    ) -> (Kept, Vec<String>) {
        let said = RefCell::new(Vec::new());
        let kept = RefCell::new(VecDeque::from(kept));
        let heard = heard(&Ask {
            commit: "abc0123",
            kept: &|| {
                let next = kept.borrow_mut().pop_front();
                next.expect("what was kept was read more often than the case gave it")
            },
            unasked: &|| unasked.map(str::to_owned),
            unread: &|_| unread.iter().map(|area| (*area).to_owned()).collect(),
            run,
            say: &|line| said.borrow_mut().push(line.to_owned()),
        });
        assert!(
            kept.borrow().is_empty(),
            "what was kept wasn't read as often as the case gave it"
        );
        (heard, said.into_inner())
    }

    /// [`hears_past`], where no line leaves a step unread.
    fn hears(
        kept: Vec<Kept>,
        unasked: Option<&str>,
        run: &dyn Fn() -> io::Result<Command>,
    ) -> (Kept, Vec<String>) {
        hears_past(kept, unasked, &[], run)
    }

    /// The stand-in in `folder`, stopped after `seconds`.
    fn stopped_after(folder: &Path, seconds: &str) -> Command {
        let mut sh = within(Path::new("sh"), seconds);
        sh.arg(folder.join("merge-net"));
        sh
    }

    /// The stand-in in `folder`, held to a limit no busy machine makes
    /// a quick one reach.
    fn held(folder: &Path) -> Command {
        stopped_after(folder, "20")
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
    fn a_head_needs_was_never_asked_of_is_asked_by_ready_and_told_so() {
        let says = format!("echo \"no: nothing, ready asks: ${ASKED_BY_READY}\"");
        let folder = stand_in("never", &says);
        let kept = vec![unheard(), Ok(naming(&[]))];
        let (heard, said) = hears(kept, None, &|| Ok(held(&folder)));
        assert_eq!(
            heard,
            Ok(naming(&[])),
            "a head needs was never asked of wasn't heard by what ready's own ask kept"
        );
        assert!(
            said.iter()
                .any(|line| line == "needs: no: nothing, ready asks: 1"),
            "the needs ready asked wasn't told that ready asks: {said:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_line_whose_names_are_patterns_is_asked_again() {
        // The round on this change (F31): a needs asked by hand before
        // the gate passed keeps patterns, no pass is held against one,
        // and the refusal told its writer to ask needs again.
        let folder = stand_in("patterns", "printf 'yes:\\n  vm-disk-a\\n'");
        let kept = vec![Ok(naming(&["vm-disk-*"])), Ok(naming(&["vm-disk-a"]))];
        let (heard, _) = hears(kept, None, &|| Ok(held(&folder)));
        assert_eq!(
            heard,
            Ok(naming(&["vm-disk-a"])),
            "a line of patterns wasn't asked again and heard by the names kept since"
        );
        assert_eq!(
            was_asked(&folder),
            "needs\n",
            "needs wasn't asked once of a head whose line names patterns"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_step_ready_s_own_ask_left_unread_is_refused_by_name_however_often() {
        // `needs` asks for more than tests a pass is held against: a VM
        // test sent through a changed nix-offload keeps no name. Asked
        // by hand, its writer read that; asked here, he hasn't yet, and
        // a merge asked through ready follows its yes at once.
        let folder = stand_in("there", "printf 'yes:\\nsend one VM test through\\n'");
        let refused = |heard: Kept, when: &str| {
            let why = heard.expect_err(when);
            assert!(
                why.contains("send one VM test through the changed nix-offload")
                    && why.contains("run needs there yourself, as /")
                    && why.contains(" needs (this merge-net")
                    && why.contains("abc0123"),
                "the refusal doesn't name the step, its commit, or what lifts it: {why}"
            );
        };
        // In the ask that fetched the answer.
        let kept = vec![unheard(), Ok(naming(&[]))];
        let (heard, said) = hears_past(kept, None, &["nix-offload"], &|| Ok(held(&folder)));
        refused(heard, "a step passed in the ask that fetched it");
        assert!(
            said.iter()
                .any(|line| line == "needs: send one VM test through"),
            "the step needs asks for wasn't said above the refusal: {said:?}"
        );
        // And in each ask after, where the line is read as kept.
        for kept in [naming(&[]), naming(&["vm-one"])] {
            let (heard, said) = hears_past(vec![Ok(kept)], None, &["nix-offload"], &|| {
                Ok(held(&folder))
            });
            refused(
                heard,
                "a step passed in an ask after the one that fetched it",
            );
            assert!(said.is_empty(), "needs was asked again: {said:?}");
        }
        assert_eq!(
            was_asked(&folder),
            "needs\n",
            "needs was asked more than the once that fetched the answer"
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
        // As a needs told that ready asks ends where only an
        // evaluation would answer.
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

    /// Whether the process `pid` names is still there, by a signal that
    /// does nothing.
    fn lives(pid: &str) -> bool {
        Command::new("sh")
            .args(["-c", &format!("kill -0 {pid} 2>/dev/null")])
            .status()
            .is_ok_and(|ended| ended.success())
    }

    #[test]
    fn a_needs_that_runs_on_is_stopped_with_what_it_started() {
        let folder = stand_in("runs-on", "sleep 30 & echo $! > \"$0.started\"; wait");
        let began = Instant::now();
        // Five seconds, in which sh has long written what it started.
        let (heard, said) = hears(vec![Ok(nameless())], None, &|| {
            Ok(stopped_after(&folder, "5"))
        });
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
        let started = fs::read_to_string(folder.join("merge-net.started"))
            .expect("the stand-in kept what it started");
        let gone = Instant::now() + Duration::from_secs(5);
        while lives(started.trim()) && Instant::now() < gone {
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(
            !lives(started.trim()),
            "what a stopped needs started runs on past it"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_needs_killed_past_its_limit_is_said_as_stopped() {
        // What `timeout` ends as where the stop wasn't enough.
        let folder = stand_in("killed", "exit 137");
        let (_, said) = hears(vec![unheard()], None, &|| Ok(held(&folder)));
        assert!(
            said.last().is_some_and(|why| why.contains("was stopped")),
            "a needs that had to be killed isn't said as stopped: {said:?}"
        );
        let _ = fs::remove_dir_all(&folder);
        // And where the kill reached `timeout` too, as it does sent to
        // the group: what ran ends by the signal, with no exit code.
        let folder = stand_in("killed-whole", "kill -9 $$");
        let (_, said) = hears(vec![unheard()], None, &|| Ok(held(&folder)));
        assert!(
            said.last().is_some_and(|why| why.contains("was stopped")),
            "a needs ended by the kill itself isn't said as stopped: {said:?}"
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
    fn an_ask_whose_folder_is_already_there_names_it_and_leaves_it_be() {
        let folder = stand_in("taken", "echo unasked");
        let taken = folder.join("taken");
        fs::create_dir(&taken).expect("the folder another left");
        fs::write(taken.join("said"), "another's").expect("the file another left");
        let error = answered_in(&taken, held(&folder))
            .expect_err("an ask wrote where something already was");
        assert!(
            error.to_string().contains(&taken.display().to_string()),
            "the ask doesn't name the folder it couldn't make: {error}"
        );
        assert_eq!(
            fs::read_to_string(taken.join("said")).ok().as_deref(),
            Some("another's"),
            "what another left at the name was written or removed"
        );
        assert!(
            was_asked(&folder).is_empty(),
            "needs was asked with nowhere of the ask's own to keep its answer"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn an_ask_removes_the_folder_it_made() {
        let folder = stand_in("cleared", "echo said; echo noted >&2");
        let made = folder.join("made");
        let (said, noted, ended) =
            answered_in(&made, held(&folder)).expect("the stand-in answered");
        assert_eq!(
            (said.as_str(), noted.as_str(), ended.code()),
            ("said\n", "noted\n", Some(0)),
            "what the program said, noted and ended as isn't what was read"
        );
        assert!(!made.exists(), "the ask left its folder behind");
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn what_was_heard_of_a_head_is_heard_once_and_of_another_again() {
        // The round on this change (F26): the weighing at the merge and
        // the head's own steps both hear, and a refusal given to one
        // mustn't be passed by the line the ask left for the other.
        let memo: Memo = Mutex::new(Vec::new());
        let asks = Cell::new(0);
        let refuses = || {
            asks.set(asks.get() + 1);
            Err("refused".to_owned())
        };
        let first = remembered(&memo, "a main []".to_owned(), refuses);
        let again = remembered(&memo, "a main []".to_owned(), || Ok(naming(&[])));
        assert_eq!(
            (first, again, asks.get()),
            (Err("refused".to_owned()), Err("refused".to_owned()), 1),
            "a refusal wasn't what the same head heard the second time, asked once"
        );
        let other = remembered(&memo, "b main []".to_owned(), || {
            asks.set(asks.get() + 1);
            Ok(naming(&["vm-one"]))
        });
        assert_eq!(
            (other, asks.get()),
            (Ok(naming(&["vm-one"])), 2),
            "another head was answered by what the first heard"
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
