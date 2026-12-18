//! Gives a session found in jobs a scope of its own beside the windows
//! again.
//!
//! A session's holder, mycelium's `holder` and the pi it runs, is Joel's
//! window whoever opened it, so its scope is never taken for a stray
//! (`strays` in src/main.rs). A session that reached jobs anyway stays
//! there for good, at jobs' idle weight: one moved before that rule, or
//! one started from inside jobs and split into a work scope there. On 14
//! November 37 sessions' pis had sat in jobs since a move the evening
//! before. The busiest waited 1.5 to 2.9 ms for a CPU for each ms they
//! ran, against 0.1 to 0.4 once given their scopes back, and Joel's keys
//! in two of them were the morning's slowest, p99 554 and 1,733 ms.
//!
//! So every [`EVERY`] passes, a holder found anywhere under jobs goes,
//! with each process it started that `--keep` names, into a scope of its
//! own in `--sessions`' slice, named as mycelium names one: the first
//! `--weigh` prefix and the holder's id. What those processes started
//! stays in jobs, since it's the session's work. Nothing ends: systemd
//! moves the processes into the scope it makes, and the sorter weighs and
//! holds it from then on as any session's.
//!
//! A look once read every process under jobs, 1,068 of them on 18
//! December, to find the few a holder's name fits. A process's name and
//! its parent are set when it starts and when it takes the program it
//! runs, moments apart, so each is read while it's [`YOUNG`] and kept as
//! read from then on ([`Seen`]); one that takes a holder's name later
//! than that is found when every process is read anew, each [`ANEW`]
//! looks.

use std::collections::HashMap;

use crate::Sample;

/// How many of the sorter's passes go by between looks for sessions in
/// jobs.
pub const EVERY: u32 = 5;

/// How long after it started a process is read at every look, in ticks
/// since boot: ten seconds, two looks, so one first read before it took
/// the program it runs is read once more after.
pub const YOUNG: u64 = 1000;

/// How many looks go by before every process is read anew: a minute of
/// them.
pub const ANEW: u32 = 12;

/// What the looks before read of each process under jobs, so a look reads
/// only the young and the new.
#[derive(Debug, Default)]
pub struct Seen {
    /// Each process as it was last read, by pid.
    last: HashMap<u32, Sample>,
    /// How many looks there have been since every process was read.
    looks: u32,
}

impl Seen {
    /// Each of `pids` as `read` describes it at `now`, in ticks since boot,
    /// or as an earlier look read it once it's past [`YOUNG`], until every
    /// process is read anew, each [`ANEW`] looks. One `read` gives nothing
    /// for has ended and is left out, and one not among `pids` is
    /// forgotten.
    pub fn look(
        &mut self,
        pids: &[u32],
        now: u64,
        mut read: impl FnMut(u32) -> Option<Sample>,
    ) -> Vec<Sample> {
        self.looks += 1;
        if self.looks >= ANEW {
            self.looks = 0;
            self.last.clear();
        }
        let mut last = HashMap::with_capacity(pids.len());
        let mut found = Vec::with_capacity(pids.len());
        for pid in pids {
            let kept = self
                .last
                .remove(pid)
                .filter(|proc| now.saturating_sub(proc.start) >= YOUNG);
            let Some(proc) = kept.or_else(|| read(*pid)) else {
                continue;
            };
            last.insert(*pid, proc.clone());
            found.push(proc);
        }
        self.last = last;
        found
    }
}

/// A session holder's id, from its command line: what follows `--id`
/// after the word `holder`, before any `--` that starts what it runs. An
/// id that couldn't name a unit is none.
pub fn holder_id(cmdline: &[u8]) -> Option<String> {
    let words: Vec<&[u8]> = cmdline.split(|byte| *byte == 0).collect();
    let at = words.iter().position(|word| *word == b"holder")?;
    let own: Vec<&[u8]> = words[at..]
        .iter()
        .take_while(|word| **word != b"--")
        .copied()
        .collect();
    let id = own.windows(2).find(|pair| pair[0] == b"--id")?[1];
    let named = |byte: &u8| byte.is_ascii_alphanumeric() || *byte == b'-' || *byte == b'_';
    (!id.is_empty() && id.iter().all(named)).then(|| String::from_utf8_lossy(id).into_owned())
}

/// The sessions among `procs`, the processes under jobs: each holder's id,
/// with its own pid first and then those of the processes it started whose
/// names `keep` holds. A holder is a process `keep` names whose command
/// line, as `cmdline` reads it, says it holds a session.
pub fn found(
    procs: &[Sample],
    keep: &[String],
    cmdline: impl Fn(u32) -> Option<Vec<u8>>,
) -> Vec<(String, Vec<u32>)> {
    procs
        .iter()
        .filter(|proc| keep.contains(&proc.comm))
        .filter_map(|holder| {
            let id = holder_id(&cmdline(holder.pid)?)?;
            let mut pids = vec![holder.pid];
            pids.extend(
                procs
                    .iter()
                    .filter(|proc| proc.ppid == holder.pid && keep.contains(&proc.comm))
                    .map(|proc| proc.pid),
            );
            Some((id, pids))
        })
        .collect()
}

/// Whether a session's scope already holds its holder `id`, from the
/// command lines of the processes in it: then one in jobs saying it holds
/// `id` is another, and moving it in would have it held as Joel's pi is.
pub fn held_already(cmdlines: impl IntoIterator<Item = Vec<u8>>, id: &str) -> bool {
    cmdlines
        .into_iter()
        .any(|cmdline| holder_id(&cmdline).as_deref() == Some(id))
}

/// What busctl is given to start the scope `name` in `slice` around
/// `pids`, as mycelium starts a session's: collected once it ends or
/// fails, and stopped as any session's is.
pub fn scope_call(name: &str, slice: &str, pids: &[u32]) -> Vec<String> {
    let mut args: Vec<String> = [
        "--user",
        "--quiet",
        "call",
        "org.freedesktop.systemd1",
        "/org/freedesktop/systemd1",
        "org.freedesktop.systemd1.Manager",
        "StartTransientUnit",
        "ssa(sv)a(sa(sv))",
        name,
        "fail",
        "4",
        "Slice",
        "s",
        slice,
        "Description",
        "s",
        "A session, given its scope back from jobs",
        "CollectMode",
        "s",
        "inactive-or-failed",
        "PIDs",
        "au",
    ]
    .iter()
    .map(|arg| (*arg).to_string())
    .collect();
    args.push(pids.len().to_string());
    args.extend(pids.iter().map(u32::to_string));
    args.push("0".into());
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A command line as /proc gives it, each word ending in a NUL.
    fn line(words: &[&str]) -> Vec<u8> {
        let mut line = words.join("\0").into_bytes();
        line.push(0);
        line
    }

    fn proc(own: u32, parent: u32, comm: &str) -> Sample {
        Sample {
            pid: own,
            ppid: parent,
            pgrp: own,
            comm: comm.into(),
            cpu: 0,
            start: 0,
        }
    }

    /// Looks at `pids` at `now` with each named `comm` and started at
    /// tick 100, and says what was found and which were read.
    fn look(seen: &mut Seen, pids: &[u32], now: u64, comm: &str) -> (Vec<Sample>, Vec<u32>) {
        let mut read = Vec::new();
        let found = seen.look(pids, now, |pid| {
            read.push(pid);
            Some(Sample {
                start: 100,
                ..proc(pid, 1, comm)
            })
        });
        (found, read)
    }

    #[test]
    fn a_process_past_its_first_seconds_is_kept_as_it_was_read() {
        let mut seen = Seen::default();
        let (first, read) = look(&mut seen, &[7, 8], 100 + YOUNG, "bash");
        assert_eq!(read, [7, 8], "each is read when first found");
        let (again, read) = look(&mut seen, &[7, 8], 100 + YOUNG + 500, "mycelium");
        assert!(read.is_empty(), "neither is read again");
        assert_eq!(again, first, "each is found as it was read");
    }

    #[test]
    fn a_young_process_is_read_at_every_look_as_it_may_take_a_program_yet() {
        let mut seen = Seen::default();
        look(&mut seen, &[7], 150, "bash");
        let (found, read) = look(&mut seen, &[7], 100 + YOUNG - 1, "mycelium");
        assert_eq!(read, [7]);
        assert_eq!(found[0].comm, "mycelium", "the holder it became is found");
        let (found, read) = look(&mut seen, &[7], 100 + YOUNG, "pi");
        assert!(read.is_empty(), "it's past its first seconds now");
        assert_eq!(found[0].comm, "mycelium");
    }

    #[test]
    fn a_process_that_ended_is_left_out_and_forgotten() {
        let mut seen = Seen::default();
        look(&mut seen, &[7, 8], 5000, "bash");
        let (found, _) = look(&mut seen, &[8], 5500, "bash");
        assert_eq!(found.len(), 1, "only what the walk lists is found");
        let (_, read) = look(&mut seen, &[7, 8], 6000, "bash");
        assert_eq!(read, [7], "a pid that comes again is another process");
        let gone = seen.look(&[9], 6500, |_| None);
        assert!(gone.is_empty(), "one that ended before it was read");
    }

    #[test]
    fn every_process_is_read_anew_within_a_minute_of_looks() {
        let mut seen = Seen::default();
        look(&mut seen, &[7], 5000, "bash");
        let mut looks = 1;
        let found = loop {
            looks += 1;
            let (found, read) = look(&mut seen, &[7], 5000, "mycelium");
            if !read.is_empty() || looks > ANEW {
                break found;
            }
        };
        assert_eq!(looks, ANEW, "only the look that reads all reads it");
        assert_eq!(found[0].comm, "mycelium", "a name taken late is found then");
    }

    #[test]
    fn a_holders_id_is_read_from_its_command_line() {
        let holder = line(&[
            "/nix/store/x-mycelium/bin/mycelium",
            "--realm",
            "work",
            "holder",
            "--id",
            "09b57f72",
            "--folder",
            "/home/j/basin",
            "--",
            "pi",
            "--session-id",
            "01a1",
        ]);
        assert_eq!(holder_id(&holder).as_deref(), Some("09b57f72"));
    }

    #[test]
    fn only_a_holder_has_an_id() {
        let attach = line(&["mycelium", "attach", "--id", "09b57f72"]);
        let after = line(&["mycelium", "holder", "--", "pi", "--id", "x"]);
        let unsafe_id = line(&["mycelium", "holder", "--id", "../x"]);
        let bare = line(&["mycelium", "holder", "--id"]);
        for (what, cmdline) in [
            ("an attach", attach),
            ("an --id after --", after),
            ("an id with a slash", unsafe_id),
            ("a missing id", bare),
        ] {
            assert_eq!(
                holder_id(&cmdline),
                None,
                "{what} was read as a holder's id"
            );
        }
    }

    #[test]
    fn a_session_is_its_holder_and_the_kept_processes_it_started() {
        let keep = ["pi".to_owned(), "mycelium".to_owned()];
        let procs = [
            proc(10, 1, "mycelium"),
            proc(11, 10, "pi"),
            proc(12, 11, "bash"),
            proc(13, 11, "pi"),
            proc(20, 1, "mycelium"),
            proc(30, 1, "cargo"),
        ];
        let cmdline = |pid| match pid {
            10 => Some(line(&["mycelium", "holder", "--id", "ab12", "--", "pi"])),
            20 => Some(line(&["mycelium", "attach", "--id", "ab12"])),
            30 => Some(line(&["cargo", "holder", "--id", "cd34"])),
            _ => Some(Vec::new()),
        };
        assert_eq!(
            found(&procs, &keep, cmdline),
            [("ab12".to_owned(), vec![10, 11])],
            "a session took in its work, a subagent's pi, an attach or a process nothing keeps"
        );
    }

    #[test]
    fn a_session_whose_holder_ended_is_none() {
        let keep = ["mycelium".to_owned()];
        let procs = [proc(10, 1, "mycelium")];
        assert_eq!(found(&procs, &keep, |_| None), []);
    }

    #[test]
    fn a_scope_holding_its_holder_already_takes_no_other() {
        let holder = line(&["mycelium", "holder", "--id", "ab12", "--", "pi"]);
        let pi = line(&["pi", "--session", "s"]);
        assert!(
            held_already([pi.clone(), holder.clone()], "ab12"),
            "its holder is there"
        );
        assert!(!held_already([pi], "ab12"), "its holder isn't there");
        assert!(!held_already([holder], "cd34"), "another session's holder");
        assert!(!held_already(Vec::new(), "ab12"), "no scope");
    }

    #[test]
    fn a_sessions_scope_is_asked_for_in_its_slice_around_its_processes() {
        let call = scope_call("mycelium-pi-ab12.scope", "agents.slice", &[10, 11]);
        let at = |word: &str| call.iter().position(|arg| arg == word).unwrap();
        assert_eq!(call[at("StartTransientUnit") + 2], "mycelium-pi-ab12.scope");
        assert_eq!(call[at("Slice") + 2], "agents.slice");
        assert_eq!(call[at("PIDs") + 2..], ["2", "10", "11", "0"]);
    }
}
