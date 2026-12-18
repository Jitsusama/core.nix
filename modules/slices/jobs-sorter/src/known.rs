//! Remembers what the door read of each process, so a look a second reads
//! only what's new. The door weighs every process under its cgroup on
//! every pass, and read three files of each to do it: its stat, its
//! command line and its cgroup. With about 1,000 processes under jobs at
//! 01:40 on 2 December, that was 3,000 reads a second, and the sorter took
//! 0.19 of a core on a machine whose 12 were all busy.
//!
//! A process's start never changes, and its cgroup is where the walk that
//! found it found it, so neither is read again. Its command line changes
//! only when it execs, so it's read on each look while the process is
//! [`door::young`], when the door decides whether to hold it, and while
//! what was last read is heavy, since the sorter weighs heavy work's scope
//! at any age and a `nix develop` that execs its shell must stop counting
//! as heavy. A light command older than that is kept as it was last read,
//! so one that execs heavy work after its first five seconds isn't taken
//! for heavy, just as the door already lets it by unheld.
//!
//! A pid seen on the last look is the same process on this one: the kernel
//! hands pids out in turn up to `pid_max`, which systemd raises to
//! 4,194,304 on 64-bit machines, so a pid comes round again only after
//! millions of other starts, far more than any machine makes between two
//! looks, even looks slowed to several seconds apart.
//!
//! Whether a command is heavy is weighed once, when it's read, and kept
//! beside it: on 18 December each of about 1,000 commands kept as last
//! read was split into its words three times a look and weighed twice,
//! to be found light again.
//!
//! A walk that races a move between cgroups can list a pid twice; the first
//! is taken and the second left out, and the next look finds it where it
//! went.
//!
//! A command line read at every look is read through a file kept open
//! ([`Words`]): on 18 December the laptop's queue took in eleven processes
//! a second, so some fifty-five were young at any look, and each one's
//! command line was found by its path, opened, read and closed five times
//! over before it was kept.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

use crate::door::{self, Evaluator, heavy};
use crate::kept;

/// One process as the door weighs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub pid: u32,
    /// When it started, in clock ticks since boot.
    pub start: u64,
    /// Its command line's words joined by spaces, as last read.
    pub words: Rc<str>,
    /// The cgroup the walk found it in.
    pub scope: Rc<Path>,
    /// Whether those words are heavy work, as weighed when they were read.
    pub heavy: bool,
}

/// What was read of each process at the last look, by pid: its start, its
/// command line and whether that is heavy work.
#[derive(Default)]
pub struct Known {
    last: HashMap<u32, (u64, Rc<str>, bool)>,
}

impl Known {
    /// The processes `found` by the walk, each with its cgroup, as the door
    /// weighs them at `uptime` on a machine that names `evaluators` of its
    /// own. `start` reads a process's start and `words`
    /// its command line; either gives none for a process gone since the
    /// walk, which is left out when it had to be read. What isn't found is
    /// forgotten.
    pub fn look(
        &mut self,
        found: impl IntoIterator<Item = (u32, Rc<Path>)>,
        uptime: u64,
        evaluators: &[Evaluator],
        mut start: impl FnMut(u32) -> Option<u64>,
        mut words: impl FnMut(u32) -> Option<String>,
    ) -> Vec<Seen> {
        let found = found.into_iter();
        let most = found.size_hint().0;
        let mut now = HashMap::with_capacity(most);
        let mut seen = Vec::with_capacity(most);
        for (pid, scope) in found {
            if now.contains_key(&pid) {
                continue;
            }
            let last = self.last.remove(&pid);
            let began = match &last {
                Some((began, _, _)) => Some(*began),
                None => start(pid),
            };
            let Some(began) = began else {
                continue;
            };
            let read = match last {
                Some((_, said, false)) if !door::young(uptime, began) => Some((said, false)),
                _ => words(pid).map(|said| {
                    let heavy = weighs_heavy(&said, evaluators);
                    (Rc::from(said), heavy)
                }),
            };
            let Some((words, heavy)) = read else {
                continue;
            };
            now.insert(pid, (began, Rc::clone(&words), heavy));
            seen.push(Seen {
                pid,
                start: began,
                words,
                scope,
                heavy,
            });
        }
        self.last = now;
        seen
    }
}

/// The command line of each process the next look reads again, kept open
/// (`src/kept.rs`).
#[derive(Default)]
pub struct Words(kept::Kept<u32>);

impl Words {
    /// A process's command line as it is now, its words joined by spaces,
    /// read from its folder under `proc`, or none for one that has gone.
    pub fn of(&mut self, proc: &Path, pid: u32) -> Option<String> {
        let path = || proc.join(pid.to_string()).join("cmdline");
        // One that ended since the walk listed it is left out of the look.
        let words = self.0.bytes(&pid, path)?;
        Some(String::from_utf8_lossy(words).replace('\0', " "))
    }

    /// Closes the command line of each process but those of `seen` that
    /// a look after `uptime` reads again: the young and the heavy.
    pub fn keep_read_again(&mut self, seen: &[Seen], uptime: u64) {
        let again: HashSet<u32> = seen
            .iter()
            .filter(|seen| seen.heavy || door::young(uptime, seen.start))
            .map(|seen| seen.pid)
            .collect();
        self.0.keep_only(|pid| again.contains(pid));
    }
}

/// Whether a command line, its words joined by spaces, is heavy work on a
/// machine that names `evaluators` of its own.
fn weighs_heavy(said: &str, evaluators: &[Evaluator]) -> bool {
    heavy(&said.split_whitespace().collect::<Vec<_>>(), evaluators)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn scope(name: &str) -> Rc<Path> {
        Rc::from(Path::new("/c").join(name))
    }

    /// A light process as a look gives it.
    fn light(pid: u32, start: u64, words: &str, scope: Rc<Path>) -> Seen {
        Seen {
            pid,
            start,
            words: words.into(),
            scope,
            heavy: false,
        }
    }

    /// Looks at `found` at `uptime` with every process started at `began`
    /// and running `said`, and says what was read of whom.
    fn look(
        known: &mut Known,
        found: &[u32],
        uptime: u64,
        began: u64,
        said: &str,
    ) -> (Vec<Seen>, Vec<u32>, Vec<u32>) {
        let starts = RefCell::new(Vec::new());
        let lines = RefCell::new(Vec::new());
        let seen = known.look(
            found.iter().map(|pid| (*pid, scope("work-1.scope"))),
            uptime,
            &[],
            |pid| {
                starts.borrow_mut().push(pid);
                Some(began)
            },
            |pid| {
                lines.borrow_mut().push(pid);
                Some(said.to_owned())
            },
        );
        (seen, starts.into_inner(), lines.into_inner())
    }

    /// A stand-in /proc of the case's own whose process 7 runs `words`,
    /// and what gives it another command line at the same path.
    fn proc_of_seven(name: &str, words: &[u8]) -> (crate::tests::OwnDir, impl Fn(&[u8])) {
        let proc = crate::tests::own_dir(name);
        let folder = proc.0.join("7");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("cmdline"), words).unwrap();
        let another = move |words: &[u8]| {
            std::fs::remove_file(folder.join("cmdline")).unwrap();
            std::fs::write(folder.join("cmdline"), words).unwrap();
        };
        (proc, another)
    }

    #[test]
    fn a_command_line_is_said_with_spaces_between_its_words_whatever_bytes_it_holds() {
        let (proc, _) = proc_of_seven("words-said", b"nix\0build\0.#\xff\0");
        let mut words = Words::default();
        assert_eq!(
            words.of(&proc.0, 7).as_deref(),
            Some("nix build .#\u{fffd} ")
        );
        assert_eq!(words.of(&proc.0, 8), None, "one that has gone");
    }

    #[test]
    fn a_young_or_heavy_process_keeps_its_command_line_open_and_an_old_light_one_does_not() {
        let kept_after = |start: u64, heavy: bool| {
            let (proc, another) = proc_of_seven("words-kept", b"bash\0");
            let mut words = Words::default();
            words.of(&proc.0, 7);
            let seen = Seen {
                heavy,
                ..light(7, start, "bash", scope("work-1.scope"))
            };
            words.keep_read_again(&[seen], 10_000);
            // The file kept open is the one that stood there before.
            another(b"sleep\09\0");
            words.of(&proc.0, 7)
        };
        let (young, old) = (10_000 - door::YOUNG, 9_999 - door::YOUNG);
        assert_eq!(kept_after(young, false).as_deref(), Some("bash "));
        assert_eq!(kept_after(old, true).as_deref(), Some("bash "));
        assert_eq!(kept_after(old, false).as_deref(), Some("sleep 9 "));
    }

    #[test]
    fn a_process_no_longer_seen_has_its_command_line_closed() {
        let (proc, another) = proc_of_seven("words-gone", b"bash\0");
        let mut words = Words::default();
        words.of(&proc.0, 7);
        words.keep_read_again(&[], 10_000);
        another(b"sleep\09\0");
        assert_eq!(words.of(&proc.0, 7).as_deref(), Some("sleep 9 "));
    }

    #[test]
    fn a_process_first_seen_is_read_whole() {
        let mut known = Known::default();
        let (seen, starts, lines) = look(&mut known, &[7], 10_000, 100, "nix build");
        assert_eq!(
            seen,
            vec![Seen {
                heavy: true,
                ..light(7, 100, "nix build", scope("work-1.scope"))
            }]
        );
        assert_eq!((starts, lines), (vec![7], vec![7]));
    }

    #[test]
    fn an_old_process_seen_again_is_read_not_at_all() {
        let mut known = Known::default();
        look(&mut known, &[7], 10_000, 100, "sleep 9");
        let (seen, starts, lines) = look(&mut known, &[7], 10_100, 100, "changed");
        assert_eq!(seen, vec![light(7, 100, "sleep 9", scope("work-1.scope"))]);
        assert_eq!((starts, lines), (vec![], vec![]));
    }

    #[test]
    fn a_young_process_seen_again_has_its_command_read_again_as_it_may_have_execed() {
        let mut known = Known::default();
        let young = 100 + door::YOUNG;
        look(&mut known, &[7], young, 100, "bash");
        let (seen, starts, lines) = look(&mut known, &[7], young, 100, "nix eval .#x");
        assert_eq!(&*seen[0].words, "nix eval .#x");
        assert!(seen[0].heavy, "what it execed is weighed as it's read");
        assert_eq!((starts, lines), (vec![], vec![7]));
    }

    #[test]
    fn a_process_growing_old_keeps_its_last_young_command() {
        let mut known = Known::default();
        look(&mut known, &[7], 100 + door::YOUNG, 100, "bash");
        look(&mut known, &[7], 100 + door::YOUNG, 100, "sleep 600");
        let (seen, starts, lines) = look(&mut known, &[7], 101 + door::YOUNG, 100, "later");
        assert_eq!(&*seen[0].words, "sleep 600");
        assert_eq!((starts, lines), (vec![], vec![]));
    }

    #[test]
    fn an_old_heavy_command_is_read_again_so_an_exec_out_of_it_is_seen() {
        let mut known = Known::default();
        look(&mut known, &[7], 10_000, 100, "nix develop");
        let (seen, _, lines) = look(&mut known, &[7], 10_100, 100, "bash");
        assert_eq!(seen[0], light(7, 100, "bash", scope("work-1.scope")));
        assert_eq!(lines, vec![7]);
        let (seen, _, lines) = look(&mut known, &[7], 10_200, 100, "nix build");
        assert_eq!(seen[0], light(7, 100, "bash", scope("work-1.scope")));
        assert_eq!(lines, Vec::<u32>::new());
    }

    #[test]
    fn an_old_command_of_the_machines_own_evaluator_is_read_again() {
        let told = [Evaluator::told("dex=eval").expect("an evaluator")];
        let look = |known: &mut Known, evaluators: &[Evaluator], said: &str| {
            let mut read = false;
            let seen = known.look(
                vec![(7, scope("work-1.scope"))],
                10_000,
                evaluators,
                |_| Some(100),
                |_| {
                    read = true;
                    Some(said.to_owned())
                },
            );
            (seen[0].words.to_string(), read)
        };
        let mut known = Known::default();
        look(&mut known, &told, "dex eval //banks/x");
        assert_eq!(
            look(&mut known, &told, "bash"),
            ("bash".to_owned(), true),
            "an evaluator the machine names was kept as last read"
        );
        let mut known = Known::default();
        look(&mut known, &[], "dex eval //banks/x");
        assert_eq!(
            look(&mut known, &[], "bash"),
            ("dex eval //banks/x".to_owned(), false),
            "a program no machine names was read again as heavy work is"
        );
    }

    #[test]
    fn each_pid_keeps_its_own_start_and_command() {
        let mut known = Known::default();
        let first = known.look(
            vec![(7, scope("a.scope")), (8, scope("b.scope"))],
            10_000,
            &[],
            |pid| Some(u64::from(pid) * 10),
            |pid| Some(format!("sleep {pid}")),
        );
        let again = known.look(
            vec![(8, scope("b.scope")), (7, scope("a.scope"))],
            10_100,
            &[],
            |_| None,
            |_| None,
        );
        assert_eq!(
            first,
            vec![
                light(7, 70, "sleep 7", scope("a.scope")),
                light(8, 80, "sleep 8", scope("b.scope")),
            ]
        );
        assert_eq!(
            again,
            vec![
                light(8, 80, "sleep 8", scope("b.scope")),
                light(7, 70, "sleep 7", scope("a.scope")),
            ]
        );
    }

    #[test]
    fn a_pid_listed_twice_by_a_racing_walk_is_taken_once() {
        let mut known = Known::default();
        let seen = known.look(
            vec![(7, scope("a.scope")), (7, scope("b.scope"))],
            10_000,
            &[],
            |_| Some(100),
            |_| Some("sleep 9".to_owned()),
        );
        assert_eq!(seen, vec![light(7, 100, "sleep 9", scope("a.scope"))]);
    }

    #[test]
    fn a_process_seen_again_keeps_the_cgroup_the_walk_found_it_in() {
        let mut known = Known::default();
        look(&mut known, &[7], 10_000, 100, "sleep 9");
        let seen = known.look(
            vec![(7, scope("work-2.scope"))],
            10_100,
            &[],
            |_| None,
            |_| None,
        );
        assert_eq!(seen, vec![light(7, 100, "sleep 9", scope("work-2.scope"))]);
    }

    #[test]
    fn a_process_gone_between_the_walk_and_its_reads_is_left_out() {
        let mut known = Known::default();
        let seen = known.look(
            vec![(7, scope("work-1.scope"))],
            10_000,
            &[],
            |_| None,
            |_| None,
        );
        assert_eq!(seen, Vec::<Seen>::new());
        let seen = known.look(
            vec![(8, scope("work-1.scope"))],
            10_000,
            &[],
            |_| Some(100),
            |_| None,
        );
        assert_eq!(seen, Vec::<Seen>::new());
    }

    #[test]
    fn a_process_not_found_is_forgotten_and_read_whole_if_its_pid_comes_back() {
        let mut known = Known::default();
        look(&mut known, &[7], 10_000, 100, "sleep 9");
        look(&mut known, &[8], 10_000, 100, "sleep 9");
        let (seen, starts, lines) = look(&mut known, &[7], 10_000, 200, "nix build");
        assert_eq!(seen[0].start, 200);
        assert_eq!(&*seen[0].words, "nix build");
        assert_eq!((starts, lines), (vec![7], vec![7]));
    }
}
