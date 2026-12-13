//! An ask from another machine, as the daemon answers it: its line says
//! the machine first, its command runs in a folder made for it with the
//! account's home emptied whole and nothing of the daemon's environment,
//! the folder goes once it's answered, and no yes to it stands, nor does
//! one standing cover it. What a row of the machine's own leads to out of
//! the home is hidden from it too.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::grants::on_main;
use super::own::pipe;
use super::{
    LISTED, answer, found, holds, put_up_in, put_up_saying, row_of, saying, stored_bash, writable,
    yes,
};
use crate::common::{Running, until};

/// The machine the asks here say they're from.
const MACHINE: &str = "room-8";

/// Puts an ask up as `put_up` does, said to come from `MACHINE`, so
/// naming no tree: `tree` is only where one asked here would have run.
fn put_up_from(running: &Running, tree: &Path, id: &str, argv: &[&str]) {
    put_up_saying(running, tree, id, LISTED, argv, Some(MACHINE));
}

/// The names of the facts a row's drawer says, with what each says.
fn facts(row: &Value) -> BTreeMap<&str, &Value> {
    let said = row["drawer"]["facts"].as_array().unwrap();
    said.iter()
        .map(|fact| (fact["name"].as_str().unwrap(), &fact["said"]))
        .collect()
}

#[test]
fn an_ask_from_another_machine_runs_apart_with_the_home_emptied_whole() {
    let running = Running::releasing("asks-apart", &[LISTED]);
    let home = running.folder.join("home");
    let runtime = running.folder.join("runtime");
    // What a command from another machine must never reach: a cloud
    // login in the home, and the agent's socket in the runtime folder.
    std::fs::create_dir_all(home.join(".config/gcloud")).unwrap();
    std::fs::write(home.join(".config/gcloud/credentials.db"), "a login").unwrap();
    std::fs::create_dir_all(&runtime).unwrap();
    std::fs::write(runtime.join("ssh-agent.sock"), "").unwrap();
    let id = "a023456789abcdef0123456789abcdef";
    let bash = stored_bash();
    // Every variable it was handed, as bash says them, then its home.
    let says = "export -p; printf 'home %s\\n' \"$HOME\"";
    let named = running.folder.clone();
    put_up_from(&running, &named, id, &[bash.to_str().unwrap(), "-c", says]);
    let mut client = running.client();
    let row = row_of(&mut client, id);
    assert_eq!(
        row["drawer"]["eyebrow"],
        format!("from {MACHINE} \u{b7} TESTER"),
        "the line doesn't open with the machine: {row}"
    );
    assert_eq!(
        facts(&row).get("In"),
        Some(&&json!("an empty folder, your home out of reach")),
        "where it runs: {row}"
    );
    assert!(
        !facts(&row).contains_key("Also Runs"),
        "a tree's code was said to run: {row}"
    );
    client.ask(&yes(&row, 812));
    let answered = answer(&running, id);
    assert_eq!(answered["state"], "ran", "the answer: {answered}");

    let folder = runtime.join("passwords/apart").join(id);
    let output = answered["output"].as_str().unwrap_or_default();
    // What bash sets for itself aside, it was handed its value, a home
    // and a path alone: nothing of the daemon's, which holds the runtime
    // folder's name and more.
    let handed: Vec<&str> = output
        .lines()
        .filter_map(|line| line.strip_prefix("declare -x "))
        .map(|said| said.split('=').next().unwrap_or(said))
        .filter(|name| !["LANG", "OLDPWD", "PWD", "SHLVL", "_"].contains(name))
        .collect();
    assert_eq!(handed, ["GIVEN", "HOME", "PATH"], "its variables: {output}");
    assert!(
        output.contains(&format!("home {}\n", folder.display())),
        "its home isn't the folder made for it: {output}"
    );

    let args: Vec<String> = running.bwrapped().lines().map(str::to_owned).collect();
    let tmpfs = Path::new("--tmpfs");
    let whole = holds(
        &args,
        &[Path::new("--ro-bind"), Path::new("/"), Path::new("/")],
    );
    let emptied = holds(&args, &[tmpfs, &home]);
    assert!(
        emptied > whole,
        "the home was emptied before the disk was bound: {args:?}"
    );
    let bound = holds(&args, &[Path::new("--bind"), &folder, &folder]);
    assert!(
        bound > holds(&args, &[tmpfs, &runtime]),
        "its folder was bound before the runtime folder it lies in was emptied: {args:?}"
    );
    // Nothing of the home comes back after it's emptied, the cloud login
    // among it, and nothing of the runtime folder but its own folder.
    for arg in &args[emptied + 2..] {
        let path = Path::new(arg);
        assert!(
            !path.starts_with(&home),
            "{arg} of the home was bound back: {args:?}"
        );
        assert!(
            !path.starts_with(&runtime) || path.starts_with(&folder),
            "{arg} of the runtime folder was bound back: {args:?}"
        );
    }
    assert_eq!(
        writable(&args),
        [folder.to_str().unwrap()],
        "it may write more than its own folder: {args:?}"
    );
    holds(&args, &[Path::new("--chdir"), &folder]);
    assert!(
        !args.iter().any(|arg| Path::new(arg) == named),
        "the tree its file named was bound: {args:?}"
    );
    // What the fence's list names through a link out of the home is
    // still there once the home is emptied, so it's hidden as before.
    holds(
        &args,
        &[
            Path::new("--ro-bind"),
            Path::new("/dev/null"),
            &running.folder.join("outside-secret"),
        ],
    );
    until("its folder to go once it's answered", || !folder.exists());
}

#[test]
fn an_ask_from_another_machine_is_kept_from_what_the_machines_own_rows_lead_to() {
    // The home is emptied whole, so only what a row leads to outside it
    // is left to hide: a link to a file, a link to a folder, a row under
    // that folder passed by since bubblewrap can't mount inside what it
    // made empty, and a link to a pipe, which is no file.
    let running = Running::releasing_hiding(
        "asks-apart-own",
        &[LISTED],
        &[".own-link", ".own-way/", ".own-way/inside", ".own-pipe"],
    );
    let home = running.folder.join("home");
    let outside = running.folder.join("outside-own");
    std::fs::create_dir_all(outside.join("way")).unwrap();
    for held in ["file", "way/inside"] {
        std::fs::write(outside.join(held), "a credential").unwrap();
    }
    pipe(&outside.join("pipe"));
    for (link, to) in [
        (".own-link", "file"),
        (".own-way", "way"),
        (".own-pipe", "pipe"),
    ] {
        std::os::unix::fs::symlink(outside.join(to), home.join(link)).unwrap();
    }
    let asked = saying(&stored_bash());
    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
    let id = "a423456789abcdef0123456789abcdef";
    put_up_from(&running, &running.folder, id, &asked);
    let mut client = running.client();
    let row = row_of(&mut client, id);
    client.ask(&yes(&row, 812));
    let answered = answer(&running, id);
    assert_eq!(answered["state"], "ran", "the answer: {answered}");
    let args: Vec<String> = running.bwrapped().lines().map(str::to_owned).collect();
    let outside = std::fs::canonicalize(outside).unwrap();
    for held in ["file", "pipe"] {
        holds(
            &args,
            &[
                Path::new("--ro-bind"),
                Path::new("/dev/null"),
                &outside.join(held),
            ],
        );
    }
    let way = outside.join("way");
    holds(
        &args,
        &[Path::new("--tmpfs"), &way, Path::new("--remount-ro"), &way],
    );
    assert!(
        found(&args, &[&way.join("inside")]).is_none(),
        "bubblewrap was told to mount inside the folder it made empty: {args:?}"
    );
}

#[test]
fn no_yes_stands_for_an_ask_from_another_machine() {
    let running = Running::releasing("asks-apart-unstanding", &[LISTED]);
    let tree = on_main(&running);
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    let (here, there, again) = (
        "a123456789abcdef0123456789abcde0",
        "a223456789abcdef0123456789abcde0",
        "a323456789abcdef0123456789abcde0",
    );
    // A yes to the ask from a tree here on main stands for a week.
    put_up_in(&running, &tree, here, LISTED, &argv);
    let mut client = running.client();
    let row = row_of(&mut client, here);
    client.ask(&yes(&row, 812));
    assert_eq!(
        answer(&running, here)["state"],
        "ran",
        "the yes ran nothing"
    );
    // It covers no ask from another machine, though the item and the
    // command are the same: such an ask names no tree for a yes to
    // stand in, and the grants' own tests hold that none would cover
    // it if it did.
    put_up_from(&running, &tree, there, &argv);
    let row = row_of(&mut running.client(), there);
    assert_eq!(
        row["state"], "waiting",
        "a standing yes let another machine's ask through: {row}"
    );
    assert!(
        !facts(&row).contains_key("Yes Lasts"),
        "its yes was said to last: {row}"
    );
    // And a yes to it makes none: the same ask from that machine waits
    // on Joel again.
    let mut client = running.client();
    let row = row_of(&mut client, there);
    client.ask(&yes(&row, 812));
    let answered = answer(&running, there);
    assert_eq!(
        (&answered["state"], &answered["granted"]),
        (&json!("ran"), &Value::Null),
        "the yes: {answered}"
    );
    put_up_from(&running, &tree, again, &argv);
    assert_eq!(
        row_of(&mut running.client(), again)["state"],
        "waiting",
        "a yes to another machine's ask stood for its next"
    );
}

#[test]
fn an_ask_from_another_machine_is_not_refused_over_a_row_under_a_cache() {
    // Its command is given no cache to write, so a row under one, which
    // refuses every ask made on this machine, refuses none from another:
    // judged all the same, a machine with such a row answered no machine
    // but itself, and itself never.
    let running = Running::releasing_hiding("asks-apart-cached", &[LISTED], &[".cache/gone/token"]);
    let asked = saying(&stored_bash());
    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
    let id = "a723456789abcdef0123456789abcdef";
    put_up_from(&running, &running.folder, id, &asked);
    let mut client = running.client();
    let row = row_of(&mut client, id);
    client.ask(&yes(&row, 812));
    let answered = answer(&running, id);
    assert_eq!(
        answered["state"], "ran",
        "the answer to an ask from another machine beside a row under a cache: {answered}"
    );
}
