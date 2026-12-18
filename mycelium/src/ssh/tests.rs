use super::*;
use crate::hosted_attach::viewer::{NAME_LONGEST, NAMES_MOST, REFUSED, VARIABLE};

#[test]
fn a_link_or_an_attach_in_its_realm_is_let_through() {
    assert_eq!(
        asked(Some("mycelium link --realm work"), "work"),
        Ok(Asked::Link),
        "a node's end of a link"
    );
    assert_eq!(
        asked(
            Some("/etc/profiles/per-user/joel/bin/mycelium link --realm work"),
            "work"
        ),
        Ok(Asked::Link),
        "by whatever path the dialler names it"
    );
    assert_eq!(
        asked(Some("mycelium --realm work attach 7bf12940"), "work"),
        Ok(Asked::Attach("7bf12940".to_owned())),
        "joining a held session"
    );
    assert_eq!(
        asked(Some("mycelium --realm work holds 7bf12940 attach"), "work"),
        Ok(Asked::Attach("7bf12940".to_owned())),
        "joining it as the holds tree spells it"
    );
    assert_eq!(
        asked(
            Some("mycelium --realm work attach --host work-attended --session 0193-ab"),
            "work"
        ),
        Ok(Asked::AttachHosted {
            host: "work-attended".to_owned(),
            session: "0193-ab".to_owned(),
        }),
        "joining a conversation a pi host holds"
    );
    assert!(
        asked(
            Some("mycelium --realm work attach --host home-attended --session 0193-ab"),
            "work"
        )
        .is_err_and(|why| why.contains("is no host of realm work")),
        "but not one in a host its realm has none of"
    );
}

// The parts of a carried session's scratch cross by a stream of
// their own, which a pinned key asks as it asks a link: the same
// words with `bulk` where a link says `link`, and nothing after, so
// no word of the ask names a folder or a file.
#[test]
fn a_bulk_stream_in_its_realm_is_let_through_and_no_words_after_it() {
    assert_eq!(
        asked(Some("mycelium bulk --realm work"), "work"),
        Ok(Asked::Bulk),
        "a node's end of a bulk stream"
    );
    assert_eq!(
        asked(
            Some("/run/current-system/sw/bin/mycelium bulk --realm work"),
            "work"
        ),
        Ok(Asked::Bulk),
        "by whatever path the dialler names it"
    );
    assert_eq!(
        asked(Some("mycelium bulk --realm personal"), "work"),
        Err("a link key of realm work can't ask in realm personal".to_owned()),
        "another realm's is refused as its link is"
    );
    for more in [
        "mycelium bulk --realm work /srv/scratch",
        "mycelium bulk --realm work --state /tmp/elsewhere",
        "mycelium --realm work bulk",
        "evil/mycelium-not bulk --realm work",
    ] {
        assert_eq!(
            asked(Some(more), "work"),
            Err(format!(
                "{more:?} isn't a link, an attach or a bulk stream, all a link key may ask"
            )),
            "{more:?} is no ask a key makes"
        );
    }
}

// A view from another machine may be an agent's there, and an
// agent's view is nobody's. So the words a link key's client asks
// in may say whose the view is, after the session's id.
#[test]
fn a_hosted_attach_may_say_whose_view_it_is() {
    for by in ["person", "agent"] {
        let original = format!(
            "mycelium --realm work attach --host work-attended --session 0193-ab --by {by}"
        );
        assert_eq!(
            asked(Some(&original), "work"),
            Ok(Asked::AttachHosted {
                host: "work-attended".to_owned(),
                session: "0193-ab".to_owned(),
            }),
            "joining a conversation a pi host holds, said the {by}'s"
        );
    }
}

// Whose a view is said to be is one of two words, said once and
// last. Anything else there is refused as any words a key may
// not ask are, so no word is read as another's.
#[test]
fn a_hosted_attach_says_whose_view_it_is_in_those_words_alone() {
    for more in [
        "--by",
        "--by nobody",
        "--by=person",
        "--by person --by agent",
        "--by agent 0193-ab",
    ] {
        let original =
            format!("mycelium --realm work attach --host work-attended --session 0193-ab {more}");
        assert_eq!(
            asked(Some(&original), "work"),
            Err(format!(
                "{original:?} isn't a link, an attach or a bulk stream, all a link key may ask"
            )),
            "{more} says whose view it is in no words a key may"
        );
    }
}

#[test]
fn the_acts_a_pinned_key_reaches_are_these_alone() {
    // Pins what a linked machine's key reaches here, so an act added
    // fails until it is named below, and then core's acts check.
    let asked = [
        Asked::Link,
        Asked::Attach("7bf12940".to_owned()),
        Asked::AttachHosted {
            host: "work-attended".to_owned(),
            session: "0193-ab".to_owned(),
        },
        Asked::AttachOn {
            machine: "tern".to_owned(),
            id: "7bf12940".to_owned(),
        },
        Asked::Bulk,
        Asked::AttachBack("0123456789abcdef".to_owned()),
    ];
    assert_eq!(
        asked.iter().map(Asked::name).collect::<Vec<_>>(),
        ASKS,
        "each ask is named once"
    );
    let frames = [
        "Hello",
        "Have",
        "Message",
        "Presence",
        "Patch",
        "Ended",
        "Away",
        "Back",
        "Bidding",
        "Arrangement",
        "EndedHere",
        "Share",
        "Machine",
        "Start",
        "Steer",
        "Update",
        "Stood",
        "Stays",
        "Stops",
        "StartsOf",
        "Entries",
        "Entered",
        "Unentries",
        "Unbegun",
        "Regrow",
        "Weigh",
        "Stands",
        "Uses",
        "JoinBack",
        "Sessions",
        "Settle",
        "LayAhead",
        "SettleLanded",
        "Moves",
        "Lands",
        "Secret",
        "Take",
        "Carry",
        "End",
        "Follow",
        "Replies",
        "Run",
        "Ran",
        "Taken",
        "Unrun",
        "Feed",
        "FeedTaken",
        "Lend",
        "Lent",
        "Unlend",
        "Hypha",
        "Hands",
        "Ways",
        "Watched",
        "Got",
        "Senses",
        "Chemosense",
        "Started",
        "HandedOver",
        "Carries",
        "SwearBy",
        "Sworn",
    ];
    let says = [
        "Shares", "Holds", "Want", "Name", "Piece", "File", "Renamed",
    ];
    // What a key says on the stream its `bulk` ask opened.
    let lines = ["part", "chunk", "fetch"];
    let named: Vec<String> = ASKS
        .iter()
        .map(|name| format!("ask {name}"))
        .chain(lines.iter().map(|name| format!("bulk {name}")))
        .chain(frames.iter().map(|name| format!("frame {name}")))
        .chain(says.iter().map(|name| format!("share {name}")))
        .collect();
    assert_eq!(acts(), named, "an act was added or taken away");
}

#[test]
fn a_session_held_on_another_machine_is_asked_by_its_machine_and_its_hold() {
    assert_eq!(
        asked(
            Some("mycelium --realm work attach --on tern 7bf12940"),
            "work"
        ),
        Ok(Asked::AttachOn {
            machine: "tern".to_owned(),
            id: "7bf12940".to_owned(),
        }),
        "joining through this machine a session held on another"
    );
    assert_eq!(
        asked(
            Some("mycelium --realm personal attach --on tern 7bf12940"),
            "work"
        ),
        Err("a link key of realm work can't ask in realm personal".to_owned()),
        "and in its own realm alone"
    );
}

#[test]
fn a_session_on_another_machine_is_asked_in_no_words_but_a_machines_and_a_holds() {
    let longest = "a".repeat(63);
    for machine in ["tern", "Tern-2", "7tern", longest.as_str()] {
        let original = format!("mycelium --realm work attach --on {machine} 7bf12940");
        assert!(
            asked(Some(&original), "work").is_ok(),
            "{machine:?} is shaped as a machine's name"
        );
    }
    let longer = "a".repeat(64);
    for machine in [
        "-oProxyCommand=id",
        "-tern",
        "tern.example",
        "../tern",
        "tern_2",
        "worker@tern",
        "tern:22",
        longer.as_str(),
    ] {
        let original = format!("mycelium --realm work attach --on {machine} 7bf12940");
        assert_eq!(
            asked(Some(&original), "work"),
            Err(format!("{machine:?} is shaped as no machine's name")),
            "a machine named in other letters is refused"
        );
    }
    for id in [
        "7bf1294",
        "7bf129400",
        "7BF12940",
        "7bf1294g",
        "--host=x",
        "../7bf12",
        ".7bf1294",
    ] {
        let original = format!("mycelium --realm work attach --on tern {id}");
        assert_eq!(
            asked(Some(&original), "work"),
            Err(format!("{id:?} is shaped as no hold's id")),
            "a hold named in other letters is refused"
        );
    }
    for more in [
        "mycelium --realm work attach --on tern",
        "mycelium --realm work attach --on tern 7bf12940 -- ssh tern",
        "mycelium --realm work attach --on tern 7bf12940 --through-here",
        "mycelium --realm work attach --on tern --host work-attended --session 0193-ab",
        "mycelium --realm work holds 7bf12940 attach --on tern",
    ] {
        assert!(
            asked(Some(more), "work")
                .is_err_and(|why| why.contains("isn't a link, an attach or a bulk stream")),
            "{more:?} is no ask a key makes"
        );
    }
}

// Round council-20261206T214342956-000066 (F16, F19): a key's ask is
// held to plain words before either shape is read, so nothing above
// hands either a letter a shell reads; the end that asks holds a
// peer's own text to the same two shapes, with no such sieve first.
#[test]
fn a_machines_name_and_a_holds_id_are_each_one_word_no_shell_reads() {
    for machine in ["tern", "Tern-2", "7tern"] {
        assert!(shaped_as_a_machine(machine), "{machine:?} names a machine");
    }
    for machine in [
        "",
        "tern;id",
        "$(id)",
        "`id`",
        "tern id",
        "tern'",
        "tern\"",
        "tern|id",
        "tern&",
        "tern>x",
        "tern\nid",
        "t\u{e9}rn",
        "-tern",
    ] {
        assert!(!shaped_as_a_machine(machine), "{machine:?} names none");
    }
    assert!(shaped_as_a_holds_id("7bf12940"), "a holder's id");
    for id in [
        "",
        "7bf1 294",
        "7bf1;294",
        "$(id)890",
        "7bf1294`",
        "7BF12940",
        "7bf1294\u{e9}",
        "7bf129400",
    ] {
        assert!(!shaped_as_a_holds_id(id), "{id:?} is no hold's id");
    }
}

#[test]
fn anything_else_is_refused_saying_why() {
    let refused = |original: Option<&str>| asked(original, "work").err();
    assert_eq!(
        refused(None),
        Some("a link key logs in to no shell".to_owned()),
        "no command is a login"
    );
    assert_eq!(
        refused(Some("mycelium link --realm personal")),
        Some("a link key of realm work can't ask in realm personal".to_owned()),
        "another realm's link"
    );
    for other in [
        "sh -c id",
        "mycelium --realm work node",
        "mycelium link --realm work --state /tmp/elsewhere",
        "evil/mycelium-not link --realm work",
    ] {
        assert!(
            refused(Some(other))
                .is_some_and(|why| why.contains("isn't a link, an attach or a bulk stream")),
            "{other:?} is refused"
        );
    }
    assert!(
        refused(Some("mycelium --realm work attach 'x; id'"))
            .is_some_and(|why| why.contains("isn't plain words")),
        "a quoted word is refused before it is read"
    );
}

#[test]
fn an_attach_can_reach_no_other_realms_sessions() {
    for original in [
        "mycelium --realm work attach ../personal.held/7bf12940",
        "mycelium --realm work holds ../personal.held/7bf12940 attach",
        "mycelium --realm work attach /run/user/1000/personal.held/7bf12940",
        "mycelium --realm work attach ..",
        "mycelium --realm work attach .hidden",
    ] {
        assert!(
            asked(Some(original), "work")
                .is_err_and(|why| why.contains("names no session held in this realm")),
            "{original:?} is refused"
        );
    }
}

#[test]
fn an_ask_left_off_the_list_is_refused() {
    assert_eq!(
        listed(Asked::Link, &["attach", "attach-hosted"]),
        Err("link isn't among the asks a link key may make".to_owned()),
        "an ask the list doesn't name"
    );
    assert_eq!(listed(Asked::Link, &ASKS), Ok(Asked::Link), "one it names");
}

// A viewer that wraps an attach names what it draws itself in a
// variable, and over a link its attach is a key's ask, which
// carries no variable. So an attach of a held session, here or
// through here, may say those names as its last words.
#[test]
fn an_attach_of_a_held_session_may_end_in_its_viewers_features() {
    let here = || Asked::Attach("7bf12940".to_owned());
    let through = || Asked::AttachOn {
        machine: "tern".to_owned(),
        id: "7bf12940".to_owned(),
    };
    for names in ["status-line", "status-line,bell-2"] {
        for (attach, joins) in [
            ("attach 7bf12940", here()),
            ("holds 7bf12940 attach", here()),
            ("attach --on tern 7bf12940", through()),
        ] {
            let original = format!("mycelium --realm work {attach} --viewers {names}");
            assert_eq!(
                asked(Some(&original), "work"),
                Ok(joins),
                "{attach:?} saying its viewer draws {names}"
            );
        }
    }
}

// The names are the word of whatever holds the far machine's key,
// so they are held to the shape an attach holds its own viewer's
// to, and a list that breaks it is refused whole in the words that
// attach says, the list standing where those name the variable.
#[test]
fn a_list_no_viewer_may_say_is_refused_in_an_attachs_own_words() {
    let longer = "x".repeat(NAME_LONGEST + 1);
    let more = (0..=NAMES_MOST)
        .map(|at| format!("n{at}"))
        .collect::<Vec<_>>()
        .join(",");
    for names in [
        "Status",
        "status_line",
        "edit",
        "a,a",
        "a,,b",
        "a,",
        longer.as_str(),
        more.as_str(),
    ] {
        for attach in [
            "attach 7bf12940",
            "holds 7bf12940 attach",
            "attach --on tern 7bf12940",
        ] {
            let original = format!("mycelium --realm work {attach} --viewers {names}");
            let refused = asked(Some(&original), "work").err();
            assert_eq!(
                refused,
                Some(format!(
                    "{names:?} is no list of a viewer's features: it takes 8 names at \
                     most with a comma between, none said twice, each 1 to 32 ASCII \
                     lowercase letters, digits and dashes, and none of edit, suspend \
                     and direct, which attach says for itself"
                )),
                "{attach:?} saying {names:?} is refused"
            );
            assert_eq!(
                refused
                    .as_deref()
                    .and_then(|why| why.strip_prefix(&format!("{names:?}"))),
                REFUSED.strip_prefix(VARIABLE),
                "in the words an attach refuses its own viewer's list in"
            );
        }
    }
}

// A holder gives an id that begins with no dash, so a word that
// does is a flag's and never an id: it names no session, and the
// words after it are read as no ending of its attach.
#[test]
fn a_word_that_begins_with_a_dash_names_no_held_session() {
    for (attach, id) in [
        ("attach --on", "--on"),
        ("attach --viewers", "--viewers"),
        ("holds --viewers attach", "--viewers"),
        ("attach --viewers --viewers status-line", "--viewers"),
        ("holds -7bf12940 attach --viewers status-line", "-7bf12940"),
    ] {
        let original = format!("mycelium --realm work {attach}");
        assert_eq!(
            asked(Some(&original), "work"),
            Err(format!("{id:?} names no session held in this realm")),
            "{attach:?} names no session"
        );
    }
}

// What an attach of a held session is let end in is said once,
// last and whole. Anything else after its own words is refused as
// any words a key may not ask are, so no word is read as another's.
#[test]
fn an_attach_of_a_held_session_ends_in_no_other_words() {
    for attach in [
        "attach 7bf12940",
        "holds 7bf12940 attach",
        "attach --on tern 7bf12940",
    ] {
        for more in [
            "--viewers",
            "--viewers=status-line",
            "--viewers status-line bell-2",
            "--viewers status-line --viewers bell-2",
            "--viewers status-line 7bf12940",
            "status-line",
            "--by person",
        ] {
            let original = format!("mycelium --realm work {attach} {more}");
            assert_eq!(
                asked(Some(&original), "work"),
                Err(format!(
                    "{original:?} isn't a link, an attach or a bulk stream, all a link key may \
                     ask"
                )),
                "{attach:?} ends in no words such as {more:?}"
            );
        }
    }
    let hosted = "mycelium --realm work attach --host work-attended --session 0193-ab --viewers a";
    assert_eq!(
        asked(Some(hosted), "work"),
        Err(format!(
            "{hosted:?} isn't a link, an attach or a bulk stream, all a link key may ask"
        )),
        "and a conversation a pi host holds is asked with none"
    );
}

// A window on a machine whose link another machine dialled is joined
// back: the dialler pipes a stream to the hold, by its link key where
// the hold is on a machine it dials. That ask names a hold by its id
// alone, shaped as one, and ends there.
#[test]
fn a_piped_attach_names_a_hold_by_its_id_alone() {
    let piped = asked(
        Some("mycelium --realm work attach --piped 7bf12940"),
        "work",
    );
    assert_eq!(
        piped,
        Ok(Asked::AttachPiped("7bf12940".to_owned())),
        "joining a held session through a pipe"
    );
    assert_eq!(
        piped.map(|ask| ask.name()),
        Ok("attach"),
        "which is an attach, to a key's line that lists its asks"
    );
    assert_eq!(
        asked(Some("mycelium --realm work attach --piped self"), "work"),
        Err("\"self\" is shaped as no hold's id".to_owned()),
        "a word that is no holder's id picks no hold"
    );
    for wrong in [
        "attach --piped",
        "attach --piped 7bf12940 --viewers status-line",
        "attach --piped 7bf12940 7bf12941",
        "attach --piped --on tern 7bf12940",
        "attach --on tern --piped 7bf12940",
        "holds 7bf12940 attach --piped",
    ] {
        let original = format!("mycelium --realm work {wrong}");
        assert!(
            asked(Some(&original), "work").is_err(),
            "{wrong:?} is no ask a key may make"
        );
    }
    assert_eq!(
        asked(
            Some("mycelium --realm home attach --piped 7bf12940"),
            "work"
        ),
        Err("a link key of realm work can't ask in realm home".to_owned()),
        "and it reaches no other realm's holds"
    );
}

// The other half of a window joined back: the dialler runs, by its
// link key on the window's machine, the command that carries a stream
// to the window. That ask names a window by its token alone.
#[test]
fn a_join_dialled_back_names_its_window_by_a_token_alone() {
    let back = asked(
        Some("mycelium --realm work attach --back 0123456789abcdef"),
        "work",
    );
    assert_eq!(
        back,
        Ok(Asked::AttachBack("0123456789abcdef".to_owned())),
        "joining back the window that waits by a token"
    );
    assert_eq!(
        back.map(|ask| ask.name()),
        Ok("attach-back"),
        "an ask of its own, which a build from before lists nowhere"
    );
    assert_eq!(
        asked(Some("mycelium --realm work attach --back 7bf12940"), "work"),
        Err("\"7bf12940\" is shaped as no window's token".to_owned()),
        "a hold's id is no token"
    );
    for wrong in [
        "attach --back",
        "attach --back 0123456789abcdef 7bf12940",
        "attach --back 0123456789abcdef --viewers status-line",
        "attach --piped --back 0123456789abcdef",
        "attach --back ../0123456789abcdef",
        "attach --back 0123456789ABCDEF",
    ] {
        let original = format!("mycelium --realm work {wrong}");
        assert!(
            asked(Some(&original), "work").is_err(),
            "{wrong:?} is no ask a key may make"
        );
    }
    assert_eq!(
        asked(
            Some("mycelium --realm home attach --back 0123456789abcdef"),
            "work"
        ),
        Err("a link key of realm work can't ask in realm home".to_owned()),
        "and it reaches no other realm's windows"
    );
}
