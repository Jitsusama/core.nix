//! The words a join runs over ssh, and one elsewhere served as one
//! here.

use super::*;

// WCJQSG (2026-11-23): a window joined over a dock's address froze
// when the dock was taken away, SSH waiting on what it had sent with
// no error, so it was never joined again.
#[test]
fn words_over_ssh_are_kept_alive_unless_they_say_otherwise() {
    assert_eq!(
        kept_alive(words(&[
            "ssh", "-t", "--", "skiff", "mycelium", "attach", "5e55"
        ])),
        words(&[
            "ssh",
            "-o",
            "ServerAliveInterval=5",
            "-o",
            "ServerAliveCountMax=3",
            "-o",
            "ConnectTimeout=15",
            "-t",
            "--",
            "skiff",
            "mycelium",
            "attach",
            "5e55"
        ]),
        "words a node served before it gave them itself"
    );
    assert_eq!(
        kept_alive(words(&[
            "/usr/bin/ssh",
            "-oserveraliveinterval=30",
            "-o",
            "ServerAliveCountMax 9",
            "skiff"
        ])),
        words(&[
            "/usr/bin/ssh",
            "-o",
            "ConnectTimeout=15",
            "-oserveraliveinterval=30",
            "-o",
            "ServerAliveCountMax 9",
            "skiff"
        ]),
        "its own, in whatever case or form, are kept"
    );
    let served = words(&[
        "ssh",
        "-t",
        "-o",
        "ServerAliveInterval=5",
        "-o",
        "ServerAliveCountMax=3",
        "-o",
        "ConnectTimeout=15",
        "--",
        "skiff",
        "mycelium",
    ]);
    assert_eq!(kept_alive(served.clone()), served, "none given twice");
    let after = words(&["ssh", "--", "skiff", "ssh", "-o", "ServerAliveInterval=1"]);
    assert_eq!(
        kept_alive(after)[1..5],
        words(&["-o", "ServerAliveInterval=5", "-o", "ServerAliveCountMax=3"]),
        "words after the destination are the command's, not SSH's"
    );
    let program = words(&["moorage-link", "run", "sandbox-1", "--", "ssh"]);
    assert_eq!(
        kept_alive(program.clone()),
        program,
        "nor any program but SSH"
    );
}

// Joel's home, 9 December 2026: power blips took the network away
// for three minutes, and each of four windows came back a minute
// after it did. A try begun while packets went nowhere waits in
// SSH's connecting for as long as the system lets one, minutes,
// and no try follows until it ends. The cause is read, not shown:
// these hold the words run, and SSH's own bound is SSH's.
#[test]
fn words_over_ssh_are_bound_in_connecting_unless_they_say_otherwise() {
    let bound = words(&["-o", "ConnectTimeout=15"]);
    let served = words(&[
        "ssh",
        "-t",
        "-o",
        "ServerAliveInterval=5",
        "-o",
        "ServerAliveCountMax=3",
        "--",
        "skiff",
        "mycelium",
        "attach",
        "5e55",
    ]);
    let kept = kept_alive(served.clone());
    assert_eq!(
        (&kept[..1], &kept[1..3], &kept[3..]),
        (&served[..1], &bound[..], &served[1..]),
        "words a node serves, which name no bound, are given one before all they say"
    );
    for own in [
        &["ssh", "-o", "ConnectTimeout=20", "skiff"][..],
        &["ssh", "-oconnecttimeout=20", "skiff"],
        &["/usr/bin/ssh", "-o", "connecttimeout 20", "--", "skiff"],
    ] {
        let kept = kept_alive(words(own));
        let bounds = (kept.iter())
            .filter(|word| named(word.strip_prefix("-o").unwrap_or(word)) == "connecttimeout")
            .count();
        assert_eq!(
            bounds, 1,
            "a bound the words give is theirs to keep, and the only one: {kept:?}"
        );
    }
    let after = words(&["ssh", "--", "skiff", "ssh", "-o", "ConnectTimeout=1"]);
    assert_eq!(
        kept_alive(after)[5..7],
        bound,
        "words after the destination are the command's, not SSH's"
    );
    let program = words(&["moorage-link", "run", "sandbox-1", "--", "ssh"]);
    assert_eq!(
        kept_alive(program.clone()),
        program,
        "nor is any program but SSH given one"
    );
}

#[test]
fn a_join_elsewhere_is_served_as_one_here_carrying_the_words_there() {
    let joins = words(&["mycelium", "--realm", "work", "attach", "5e55"]);
    let there = words(&["ssh", "-t", "--", "skiff", "mycelium", "attach", "5e55"]);
    assert_eq!(
        served("skiff", &joins, there.clone()),
        words(&[
            "mycelium", "--realm", "work", "attach", "--on", "skiff", "5e55", "--", "ssh", "-t",
            "--", "skiff", "mycelium", "attach", "5e55"
        ]),
        "the realm kept, the machine named, and the words there carried whole"
    );
    let hosted = words(&[
        "mycelium",
        "--realm",
        "work",
        "attach",
        "--host",
        "h",
        "--session",
        "c",
    ]);
    assert_eq!(
        served("skiff", &hosted, there.clone())[..9],
        words(&[
            "mycelium",
            "--realm",
            "work",
            "attach",
            "--on",
            "skiff",
            "--host",
            "h",
            "--session"
        ]),
        "a hosted conversation is named as it is there"
    );
    assert_eq!(
        served("skiff", &words(&["mycelium", "link"]), there.clone()),
        there,
        "words that join nothing are run there as they are"
    );
}
