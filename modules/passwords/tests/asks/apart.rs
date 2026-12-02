//! An ask from another machine, as the daemon answers it: its line says
//! the machine first, its command runs in a folder made for it with the
//! account's home emptied whole and nothing of the daemon's environment,
//! the folder goes once it's answered, and no yes to it stands, nor does
//! one standing cover it.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::grants::on_main;
use super::{LISTED, answer, holds, put_up_in, row_of, saying, stored_bash, writable, yes};
use crate::common::{Running, until};

/// The machine the asks here say they're from.
const MACHINE: &str = "room-8";

/// Puts an ask up as `put_up` does, said to come from `MACHINE`. It
/// names `tree` as any ask names one, which the daemon must never run
/// it in, nor read as where it's from.
fn put_up_from(running: &Running, tree: &Path, id: &str, argv: &[&str]) {
    let asks = running.asks();
    std::fs::create_dir_all(&asks).unwrap();
    let asked_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let ask = json!({
        "version": 1, "id": id, "asked_ms": u64::try_from(asked_ms).unwrap(),
        "session": "TESTER", "quest": null, "item": LISTED,
        "why": "To try the line.", "argv": argv,
        "tree": tree.to_str().unwrap(), "given": "GIVEN", "minutes": 1,
        "from": MACHINE,
    });
    let aside = asks.join(format!(".{id}.writing"));
    std::fs::write(&aside, ask.to_string()).unwrap();
    std::fs::rename(&aside, asks.join(format!("{id}.ask.json"))).unwrap();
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
    // command are the same and its file names that very tree.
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
