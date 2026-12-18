//! Whether a run built anything, by its log.
//!
//! The net reads how long a check runs from its passes
//! (`State::lasted`), and a pass says how long the net waited for it.
//! A run of a check that passed at its commit already, or whose build
//! a store holds, builds nothing and passes in seconds: on 8 December
//! vm-desktop-keeps-pace, 24 minutes long, passed so in 5 s, was read
//! as the next round's shortest test, and that round stood 22 minutes
//! for it.
//!
//! Nothing in a pass's length tells one that built nothing from one
//! that built: most checks take seconds, and a test of nine minutes
//! passed once in 1750 s under load. The log does. Nix says
//! `building '/nix/store/…'` for each derivation it builds, and the
//! run of 5 s said only that the check "passed at 72c9482028fb
//! already, so it isn't built again". So a pass whose run said
//! something and named nothing built is kept as one that built
//! nothing (`State::record_unbuilt`), says nothing of how long its
//! check takes, and is said in the net's log.
//!
//! That leans on nix's words. Should it come to say that line some
//! other way, every pass would read as one that built nothing, each
//! said in the log, and no check's figure would move. So a pass of
//! `COUNTED_FROM` seconds or more is never read so: a test long enough
//! to run behind its round keeps its length whatever nix says. A run
//! that built nothing and waited that long for a builder is counted
//! too, and reads its test long, which costs a place behind a round
//! where the other way a round stands for the test.
//!
//! A log is one file for a commit, a check and a run's number, written
//! on after what an earlier run of the same left there: the log of
//! that 5 s pass held a whole run of 1394 s before its two lines. So
//! only what this run wrote is read.

use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::Path;

/// How a line of nix's begins that says it builds a derivation.
const BUILDING: &[u8] = b"building '/nix/store/";

/// The seconds from which a pass is never read as one that built
/// nothing: what a test takes to run behind its round.
const COUNTED_FROM: u64 = super::trailing::FROM;

/// How many bytes `log` holds now: where a run about to write to it
/// begins.
pub fn length(log: &Path) -> u64 {
    // A log not there yet holds nothing: the run makes it.
    std::fs::metadata(log).map_or(0, |log| log.len())
}

/// Whether the run that passed in `took` seconds, and wrote `log` from
/// byte `from` on, built nothing: it took under `COUNTED_FROM`, said
/// something, and nix said of no derivation that it builds it. A log
/// that doesn't read says nothing either way, and its pass counts.
pub fn nothing(log: &Path, from: u64, took: u64) -> bool {
    took < COUNTED_FROM && said_and_built_nothing(log, from).unwrap_or(false)
}

/// Whether `log` from byte `from` on holds a line and none of nix
/// building a derivation.
fn said_and_built_nothing(log: &Path, from: u64) -> std::io::Result<bool> {
    let mut log = File::open(log)?;
    log.seek(SeekFrom::Start(from))?;
    let mut log = BufReader::new(log);
    // How far this line agrees with nix's words so far, none once it
    // differs. Read by bytes, a piece at a time, and never a whole
    // line: a test's output need not be text, nor end its lines.
    let (mut agrees, mut said) = (Some(0), false);
    loop {
        let piece = log.fill_buf()?;
        if piece.is_empty() {
            return Ok(said);
        }
        for byte in piece {
            said = true;
            if *byte == b'\n' {
                agrees = Some(0);
                continue;
            }
            agrees = agrees
                .filter(|at| BUILDING.get(*at) == Some(byte))
                .map(|at| at + 1);
            if agrees == Some(BUILDING.len()) {
                return Ok(false);
            }
        }
        let read = piece.len();
        log.consume(read);
    }
}

/// How nix's own line begins when it couldn't clear a path of the
/// store here to make it again.
const KEPT: &str = "error: cannot unlink \"/nix/store/";

/// How that line ends where something on the machine held the path.
const IN_USE: &str = "\": Device or resource busy";

/// How the store here kept a failed run from building anything, as the
/// net's journal says it after "the nix store here"; none where the
/// run built, or failed of itself. `own` gives the lines the run
/// wrote, each time it's asked.
///
/// No daemon answered at the store's socket (`unasked.rs`), the store
/// wouldn't take the run's connection (`world.rs`'s `unopened`), or
/// it couldn't clear a path to make it again. On 16
/// December a sweep on the net's machine took a settings file's
/// validity and couldn't remove the file under a mount, so every build
/// that needed it ended on nix's `cannot unlink` before its test
/// began: one VM test failed 2 of 2 at five merges, was said as a red
/// of main, and the net searched 62 merges for what broke it.
pub fn kept_by_the_store<Lines>(own: impl Fn() -> Lines) -> Option<String>
where
    Lines: Iterator<Item = String>,
{
    if super::unasked::said(own()).is_some() {
        return Some(super::unasked::WHY.to_owned());
    }
    if crate::world::unopened(own()) {
        return Some("wouldn't take a connection".to_owned());
    }
    uncleared(own()).map(|path| {
        format!("couldn't clear /nix/store/{path}, which something there holds, to make it again")
    })
}

/// The path under the store that nix said it couldn't clear because
/// something held it, where no line says a build failed, which
/// outranks it. Only nix's own lines are read: a build's come with its
/// name before them.
fn uncleared(log: impl IntoIterator<Item = impl AsRef<str>>) -> Option<String> {
    let mut path = None;
    for line in log {
        let line = line.as_ref().trim_start();
        if crate::world::FAILED_BUILDS
            .iter()
            .any(|start| line.starts_with(start))
        {
            return None;
        }
        if path.is_none() {
            path = line
                .strip_prefix(KEPT)
                .and_then(|rest| rest.strip_suffix(IN_USE))
                .map(str::to_owned);
        }
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A log holding `text`, in a folder of this case's own, and the
    /// folder.
    fn log_of(name: &str, text: &[u8]) -> (std::path::PathBuf, std::path::PathBuf) {
        let folder =
            std::env::temp_dir().join(format!("merge-net-built-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let log = folder.join("run.log");
        std::fs::write(&log, text).unwrap();
        (log, folder)
    }

    const BUILT: &[u8] = b"these 2 derivations will be built:\n\
        building '/nix/store/abc-vm-test-run-x.drv'...\n\
        vm-test-run-x> [1394.27s] (finished: cleanup, in 0.51 seconds)\n";
    /// A test's own output that holds nix's words, as of a nix run in
    /// the machine under test: no line of the nix that ran the test.
    const INNER: &[u8] = b"vm-test-run-x> machine # building '/nix/store/def-inner.drv'...\n";
    const ALREADY: &[u8] = b"nix-offload: checks.x86_64-linux.vm-x passed at 72c9482028fb \
        already, so it isn't built again\n";
    /// A run whose build the builder's store held: lines that begin
    /// near nix's words and name no derivation built.
    const HELD: &[u8] = b"nix-offload: building on the lent builder b\n\
        building on b\n\
        building '/nix/var/elsewhere'\n\
        copying path '/nix/store/abc-vm-test-run-x' from 'ssh://b'...\n";

    #[test]
    fn a_run_that_said_something_and_built_nothing_is_told_by_its_log() {
        // 8 December's log: a whole run, then the lines of one that
        // built nothing, written on after it.
        let (log, folder) = log_of("after", &[BUILT, INNER, ALREADY].concat());
        let (held, held_in) = log_of("held", HELD);
        let from = u64::try_from(BUILT.len()).unwrap();
        let end = u64::try_from(BUILT.len() + INNER.len() + ALREADY.len()).unwrap();
        let came = [
            nothing(&log, from, 5),
            // The earlier run's lines are no part of this one.
            nothing(&log, 0, 5),
            // A run that wrote nothing says nothing.
            nothing(&log, end, 5),
            nothing(&folder.join("none.log"), 0, 5),
            nothing(&held, 0, 5),
        ];
        let lengths = (length(&log), length(&folder.join("none.log")));
        std::fs::remove_dir_all(&folder).unwrap();
        std::fs::remove_dir_all(&held_in).unwrap();
        assert_eq!(
            (came, lengths),
            ([true, false, false, false, true], (end, 0)),
            "a run that built nothing wasn't told from one that built, by what it alone \
             wrote and by nix's own line, or a log's length isn't its bytes"
        );
    }

    #[test]
    fn nixs_line_is_found_past_a_line_longer_than_a_piece_read() {
        // A test writes what it likes: megabytes with no line's end.
        let mut text = vec![b'b'; 100_000];
        text.extend_from_slice(b"\nbuilding '/nix/store/abc-x.drv'...\n");
        let (built, built_in) = log_of("long-line", &text);
        let mut text = vec![b'b'; 100_000];
        text.extend_from_slice(b"uilding '/nix/store/abc-x.drv'...\n");
        let (unbuilt, unbuilt_in) = log_of("long-line-only", &text);
        let came = [nothing(&built, 0, 5), nothing(&unbuilt, 0, 5)];
        std::fs::remove_dir_all(&built_in).unwrap();
        std::fs::remove_dir_all(&unbuilt_in).unwrap();
        assert_eq!(
            came,
            [false, true],
            "nix's line after a long line wasn't seen, or its words deep in one were \
             read as a line of nix's"
        );
    }

    #[test]
    fn a_pass_long_enough_to_run_behind_a_round_is_never_read_as_one_that_built_nothing() {
        // Whatever nix comes to say as it builds, a test that runs
        // long keeps its length.
        let (log, folder) = log_of("long", b"\xffnot text\nnix says it some other way\n");
        let came = [nothing(&log, 0, 899), nothing(&log, 0, 900)];
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(
            came,
            [true, false],
            "a pass under fifteen minutes whose log names nothing built wasn't read so, \
             though its log isn't text, or one of fifteen minutes was"
        );
    }

    /// Nix's own last line on 16 December, of a path a mount held.
    const HELD_PATH: &str =
        "error: cannot unlink \"/nix/store/3rhi-pi-settings.json\": Device or resource busy";

    /// The lines of `text`, as a run's own part of its log is handed.
    fn lines(text: &str) -> std::vec::IntoIter<String> {
        text.lines()
            .map(str::to_owned)
            .collect::<Vec<_>>()
            .into_iter()
    }

    #[test]
    fn a_path_the_store_couldnt_clear_is_the_machines_and_is_named() {
        let log = format!(
            "these 37 derivations will be built:\n\
             building '/nix/store/abc-pi-coding-agent.drv'...\n\
             pi-coding-agent> npm warn deprecated\n\
             {HELD_PATH}\n"
        );
        let shut = "error: cannot open connection to remote store 'daemon': refused\n";
        assert_eq!(
            (
                kept_by_the_store(|| lines(&log)).as_deref(),
                kept_by_the_store(|| lines(shut)).as_deref(),
            ),
            (
                Some(
                    "couldn't clear /nix/store/3rhi-pi-settings.json, which something there \
                     holds, to make it again"
                ),
                Some("wouldn't take a connection"),
            ),
            "a run the store here kept from building wasn't told from a failed one, or \
             its journal line names no path"
        );
    }

    #[test]
    fn a_run_no_daemon_answered_is_kept_by_the_store_as_one_it_shut_out_is() {
        // Nix's own last line of 52 runs on 18 December, word for word.
        let away = "nix-offload: no builder is lent, so this builds here\n\
                    error: cannot connect to socket at '/nix/var/nix/daemon-socket/socket': \
                    Connection refused\n";
        let failed = format!("{away}error: Cannot build '/nix/store/aaa-a-check.drv'.\n");
        assert_eq!(
            (
                kept_by_the_store(|| lines(away)).as_deref(),
                kept_by_the_store(|| lines(&failed)),
            ),
            (Some("couldn't be reached at its socket"), None),
            "a run that ended on nix finding no daemon at its socket was read as the \
             check's failure, or a build that failed beside it wasn't"
        );
    }

    #[test]
    fn a_build_that_failed_or_a_line_not_nixs_own_is_not_the_stores() {
        for log in [
            // A build's own line comes with its name before it.
            format!("a-check> {HELD_PATH}\n"),
            // A build that ran and failed is the check's, whatever
            // else the store met.
            format!("{HELD_PATH}\nerror: Cannot build '/nix/store/aaa-a-check.drv'.\n"),
            format!("error: builder for '/nix/store/aaa-a-check.drv' failed\n{HELD_PATH}\n"),
            // Another reason nix couldn't unlink isn't read.
            "error: cannot unlink \"/nix/store/3rhi-x\": Permission denied\n".to_owned(),
            "vm-test-run-x> AssertionError\n".to_owned(),
        ] {
            assert_eq!(
                kept_by_the_store(|| lines(&log)),
                None,
                "a run that failed of itself was read as one the store kept from building: {log}"
            );
        }
    }
}
