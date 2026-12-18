//! The processes of a spread realm that are no node: which a node
//! started, and which the machine's `sshd` started for a link dialled
//! from another part's machine, as Linux lists them.
//!
//! A link between two workers is a process at each end and under one
//! node at most: the end that dialled runs it, and where the far end
//! is on another machine it is `ssh` here and the worker's
//! `mycelium link` there, under that machine's `sshd`.

use std::fs;

/// Every process the machine says it runs.
fn every() -> Vec<u32> {
    let Ok(processes) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    processes
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<u32>().ok())
        .collect()
}

/// The name Linux keeps for `pid`'s program, its first fifteen
/// letters, and the process that started it: none for one that has
/// gone.
fn named(pid: u32) -> Option<(String, u32)> {
    // A process that went between the listing and this read has no
    // file here: it runs no more, so nothing of it is counted.
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // The name stands in brackets and may hold any letter, a bracket
    // too: it runs from the first opened to the last closed.
    let (before, after) = stat.rsplit_once(')')?;
    let parent = after.split_whitespace().nth(1)?.parse().ok()?;
    Some((before.split_once('(')?.1.to_owned(), parent))
}

/// The processes any of `parents` started that still run.
pub fn children(parents: &[u32]) -> Vec<u32> {
    (every().into_iter())
        .filter(|&pid| named(pid).is_some_and(|(_, parent)| parents.contains(&parent)))
        .collect()
}

/// What the links between this part's machine and another's run that
/// a count of a node's own processes leaves out or mixes, each with
/// what it is: of `dialled`, the processes this part's workers' nodes
/// started, those that are `ssh` to another part's machine, the rest
/// being the far ends of links within this part; the far ends of the
/// links another part dialled, which the machine's `sshd` started and
/// no node here did; and that `sshd`'s own processes. A machine the
/// run has alone holds no other login, so what its `sshd` runs is the
/// run's; on a shared machine the last two count every login there.
pub fn across(dialled: &[u32]) -> [(&'static str, Vec<u32>); 3] {
    let begins = |pid: u32, name: &str| named(pid).is_some_and(|(said, _)| said.starts_with(name));
    let ssh = (dialled.iter().copied())
        .filter(|&pid| named(pid).is_some_and(|(said, _)| said == "ssh"))
        .collect();
    // A login's `sshd` is named for what it does (`sshd-session`
    // since OpenSSH 9.8), and each begins with the one name.
    let sshd: Vec<u32> = (every().into_iter())
        .filter(|&pid| begins(pid, "sshd"))
        .collect();
    let far = (children(&sshd).into_iter())
        .filter(|&pid| !begins(pid, "sshd"))
        .collect();
    [
        (
            "a worker's own link's process that is ssh to another part",
            ssh,
        ),
        ("a link another part dialled, its far end here", far),
        ("the machine's sshd, its every process", sshd),
    ]
}
