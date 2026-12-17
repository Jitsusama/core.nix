//! A tick on a machine a node made, over a scratch mesh: a session runs
//! by its node's word, though its presence's owner is the node; a busy
//! machine holds its asks but one of a session idle two hours; and its
//! hypha's asker is read from its README.
//! A presence is read as running only where it names this machine's
//! boot, which each case reads as the tick does, so on a machine with
//! no `/proc` to say one, where no tick asks anyone, they show nothing.

use super::*;

/// The hypha the cell here is on.
const HYPHA: &str = "QEST-20261217-WORKR1";

/// What a wake says of who hears next, to one whose hypha names CGFUHT.
const HEARS: &str = "CGFUHT, which asked for its hypha, hears of it if this is unanswered at two \
                     hours idle.";

/// This machine's boot, as a tick reads it.
fn boot() -> Option<String> {
    let id = fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
    Some(id.trim().to_owned())
}

fn stamp(at: i64) -> String {
    jiff::Timestamp::from_second(at)
        .expect("a moment")
        .to_string()
}

/// Lays the presence of a session nobody leads or drives as its node
/// keeps it in `boot`: its owner the node, which is no pi and names no
/// start, its last turn ended at `turned`, a step named.
fn lay(scratch: &Scratch, boot: &str, turned: i64) {
    let kept = serde_json::json!({
        "session": "s-w",
        "addresses": ["WORKR1"],
        "state": "listening",
        "at": stamp(turned),
        "byNode": true,
        "owner": {"pid": 1, "bootId": boot, "startTicks": 3_374_171},
        "quest": HYPHA,
        "driven": false,
        "doing": {"next": "Merge #12"},
        "usage": {"turns": {"last": {"at": stamp(turned - 60), "duration_ms": 60_000}}},
    });
    let presences = scratch.mesh.root.join("mesh-workflow/presence");
    fs::write(presences.join("s-w.json"), kept.to_string()).expect("a presence");
}

/// What its node says it holds here: the cell, or another session.
fn holding(session: &str) -> Here {
    Here {
        load: None,
        held: Some(BTreeSet::from([session.to_owned()])),
    }
}

/// Runs a tick at `now` on the machine read as `here`, giving what it
/// told the journal.
fn tick(scratch: &Scratch, now: i64, here: &Here) -> Vec<String> {
    let logs = scratch.root.path().join("logs");
    let quests = scratch.root.path().join("quests");
    let mut notes = Vec::new();
    let mut journal = |note: &str| notes.push(note.to_owned());
    let tick = Tick {
        now,
        paused: false,
        here,
        road: &Road::Folder,
    };
    tell_idle(
        &scratch.mesh,
        &logs,
        &quests,
        &scratch.folder,
        &tick,
        &mut journal,
    )
    .expect("a tick");
    notes
}

/// Every line laid in the scratch mesh so far: whom it is to, as what,
/// and its words.
fn laid(scratch: &Scratch) -> Vec<(String, String, String)> {
    let mut lines = scratch.mesh.sent_since_kept(0, |_| true);
    lines.sort_by(|a, b| a.id.cmp(&b.id));
    lines
        .into_iter()
        .map(|m| (m.to.join(" "), m.intent, m.text))
        .collect()
}

#[test]
fn a_session_its_node_holds_here_is_asked_though_its_presence_is_the_nodes() {
    let Some(boot) = boot() else { return };
    let scratch = Scratch::new();
    lay(&scratch, &boot, TICK - WAKE_AFTER);
    tick(&scratch, TICK, &Here::default());
    assert!(
        laid(&scratch).is_empty(),
        "told of no node, a session whose presence names no pi was asked: {:?}",
        laid(&scratch)
    );
    tick(&scratch, TICK, &holding("s-other"));
    assert!(
        laid(&scratch).is_empty(),
        "a session its node doesn't hold here was asked: {:?}",
        laid(&scratch)
    );
    tick(&scratch, TICK, &holding("s-w"));
    let lines = laid(&scratch);
    assert!(
        lines.len() == 1
            && lines[0].0 == "@WORKR1"
            && lines[0].1 == "question"
            && crate::idle::asked(&lines[0].2) == Some("WORKR1"),
        "the session its node holds here wasn't asked itself, once: {lines:?}"
    );
    // Another boot's presence is another machine's, or one left behind:
    // its node's word here is of no session that reads it.
    let elsewhere = Scratch::new();
    lay(&elsewhere, "another-boot", TICK - WAKE_AFTER);
    tick(&elsewhere, TICK, &holding("s-w"));
    assert!(
        laid(&elsewhere).is_empty(),
        "a presence of another boot was asked: {:?}",
        laid(&elsewhere)
    );
}

#[test]
fn a_tick_on_a_machine_too_busy_holds_its_ask_says_why_and_asks_once_it_is_under() {
    let Some(boot) = boot() else { return };
    let scratch = Scratch::new();
    lay(&scratch, &boot, TICK - WAKE_AFTER);
    let loaded = |one: f64| Here {
        load: Some(Load {
            one,
            processors: 48,
        }),
        ..holding("s-w")
    };
    let notes = tick(&scratch, TICK, &loaded(24.0));
    assert_eq!(
        notes,
        [
            "cadence: this machine's load is 24.00 on 48 processors, at or over half of them, so \
             1 idle session due an ask is held at this tick, asked at the first tick under, or \
             through it, one a tick, once idle two hours. None is idle two hours yet, so none \
             is asked through it."
        ],
        "the journal wasn't told why a busy machine's tick asked nobody"
    );
    assert!(
        laid(&scratch).is_empty(),
        "a session was asked at half the machine's processors: {:?}",
        laid(&scratch)
    );
    let notes = tick(&scratch, TICK + 300, &loaded(23.99));
    assert_eq!(
        notes,
        Vec::<String>::new(),
        "a tick under the bound said it held"
    );
    assert_eq!(
        laid(&scratch).len(),
        1,
        "the first tick under the bound didn't ask the session left unasked"
    );
}

#[test]
fn a_tick_on_a_machine_too_busy_asks_a_session_idle_two_hours_through_it() {
    let Some(boot) = boot() else { return };
    let scratch = Scratch::new();
    lay(&scratch, &boot, TICK - IDLE_FOR);
    let busy = Here {
        load: Some(Load {
            one: 47.55,
            processors: 48,
        }),
        ..holding("s-w")
    };
    let notes = tick(&scratch, TICK, &busy);
    assert_eq!(
        notes,
        [
            "cadence: this machine's load is 47.55 on 48 processors, at or over half of them, \
             and the one idle session due an ask is asked through it, idle two hours or more: \
             none is held at this tick."
        ],
        "the journal wasn't told that one was asked through a busy machine"
    );
    let lines = laid(&scratch);
    assert!(
        lines.len() == 1 && lines[0].0 == "@WORKR1" && lines[0].1 == "question",
        "a session idle two hours on a machine busy all day stayed unasked: {lines:?}"
    );
}

#[test]
fn a_hyphas_asker_is_read_from_its_readme_and_told_of_its_cells_unanswered_ask() {
    let Some(boot) = boot() else { return };
    let scratch = Scratch::new();
    let turned = TICK - WAKE_AFTER;
    lay(&scratch, &boot, turned);
    let hypha = scratch.root.path().join("quests").join(HYPHA);
    fs::create_dir_all(&hypha).expect("its folder");
    let readme = format!(
        "---\nid: {HYPHA}\nstatus: active\npriority: driving\nasker: CGFUHT\nlineage:\n  \
         split_from: QEST-20261217-PUR3W9\nworks-to: GEC99M\n---\n\n# A Hypha\n"
    );
    fs::write(hypha.join("README.md"), readme).expect("its README");
    tick(&scratch, TICK, &holding("s-w"));
    let lines = laid(&scratch);
    assert!(
        lines.len() == 1 && lines[0].0 == "@WORKR1" && lines[0].2.ends_with(HEARS),
        "its wake doesn't say its hypha's asker hears next: {lines:?}"
    );
    tick(&scratch, turned + IDLE_FOR, &holding("s-w"));
    let lines = laid(&scratch);
    assert!(
        lines.len() == 2
            && lines[1].0 == "@CGFUHT"
            && lines[1].1 == "finding"
            && lines[1]
                .2
                .starts_with(&format!("WORKR1 on {HYPHA} has sat idle 2 h 00 min: "))
            && lines[1].2.ends_with(crate::idle::words::ASKER_TOLD),
        "two hours idle, its ask unanswered, its hypha's asker wasn't told as a finding: \
         {lines:?}"
    );
}

#[test]
fn only_a_readmes_own_asker_names_one_and_only_where_it_reads_as_an_address() {
    let named = |front: &str| {
        let readme = format!("---\nid: QEST-1\n{front}\n---\n\n# A Hypha\n");
        let read = BTreeMap::from([("QEST-1".to_owned(), readme)]);
        askers(&read).remove("QEST-1")
    };
    for front in ["asker: CGFUHT", "asker: \"CGFUHT\"", "asker: 'CGFUHT'  "] {
        assert_eq!(
            named(front).as_deref(),
            Some("CGFUHT"),
            "`{front}` wasn't read as naming CGFUHT"
        );
    }
    for (front, why) in [
        ("status: active", "a README naming no asker"),
        (
            "lineage:\n  split_from: QEST-20261217-PUR3W9",
            "the hypha it was split from",
        ),
        ("works-to: GEC99M", "the hypha it works to"),
        ("orchestratedBy: WCJQSG", "an orchestrator a README names"),
        ("lineage:\n  asker: CGFUHT", "an asker under another field"),
        ("asker:", "an asker with no words"),
        ("asker: null", "an asker of null"),
        ("asker: cgfuht", "one in small letters"),
        ("asker: #repo/core-nix", "a group"),
        ("asker: CGFUHT and KP0L6A", "two cells"),
    ] {
        assert_eq!(named(front), None, "{why} was read as its asker");
    }
}
