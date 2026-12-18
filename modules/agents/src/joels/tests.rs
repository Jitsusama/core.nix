//! Cases of joels.rs: which wants are Joel's, what he can act on now by
//! a to-do's quest, owner and sayer, and which sessions stay joined.

use serde_json::json;

use super::*;

fn can(names: &[&str]) -> JoelCan {
    JoelCan {
        names: names.iter().map(|name| (*name).to_owned()).collect(),
        ..JoelCan::default()
    }
}

#[test]
fn a_session_elsewhere_stays_joined_through_its_machines_redial_and_no_longer() {
    let far = |address: &str, state: &str, attach: Value| {
        json!({"here": false, "state": state, "attach": attach,
            "presence": {"addresses": [address]}})
    };
    let words = || json!(["mycelium", "attach", "s"]);
    let held = |earlier: &[&str], records: &[Value]| {
        let earlier: HashSet<String> = earlier.iter().map(|one| (*one).to_owned()).collect();
        let mut still: Vec<String> = joined_still(&earlier, records.iter().map(Session))
            .into_iter()
            .collect();
        still.sort();
        still.join(" ")
    };
    let reached = [
        far("JOIN", "running", words()),
        far("BARE", "running", Value::Null),
        json!({"here": true, "presence": {"addresses": ["HOME"]}}),
    ];
    assert_eq!(
        held(&[], &reached),
        "JOIN",
        "in reach, each elsewhere the node gives words to attach to; none here"
    );
    let lost = [
        far("JOIN", "unreachable", Value::Null),
        far("BARE", "unreachable", Value::Null),
    ];
    assert_eq!(
        held(&["JOIN"], &lost),
        "JOIN",
        "out of reach, the node giving no words, one held before is held still"
    );
    assert_eq!(
        held(&[], &lost),
        "",
        "one never held, as after the daemon started mid-redial, is not"
    );
    assert_eq!(
        held(&["JOIN", "GONE"], &[far("JOIN", "running", Value::Null)]),
        "",
        "back in reach with no words it is held no more, nor is one heard no longer"
    );
}

#[test]
fn an_action_is_joels_only_while_he_can_do_it_now() {
    let presence = json!({"wants": {"kind": "action"}, "owns": ["QEST-A"], "addresses": ["P"]});
    assert!(
        asks_joel(Some(&presence), false, &can(&["QEST-A"])),
        "its quest has his item"
    );
    assert!(
        asks_joel(Some(&presence), false, &can(&["P"])),
        "the session itself has"
    );
    assert!(
        !asks_joel(Some(&presence), false, &can(&["QEST-B"])),
        "another's isn't his"
    );
    let odd = json!({"wants": {"kind": "action"}, "addresses": ["A-B"]});
    assert!(
        !asks_joel(Some(&odd), false, &can(&["A-B"])),
        "nor one for a name that's no address"
    );
}

#[test]
fn joel_can_act_for_each_to_do_now_by_its_quest_and_owner() {
    let records = [
        json!({"state": "now", "item": {"quest": "QEST-20261106-reef01"}}),
        json!({"state": "now", "item": {"quest": "slack", "owner": {"address": "P"}}}),
        json!({"state": "later", "item": {"quest": "QEST-B"}}),
        json!({"kind": "look", "state": "waiting"}),
    ];
    let can = JoelCan::from_to_dos(&records);
    for name in ["QEST-20261106-reef01", "REEF01", "slack", "SLACK", "P"] {
        assert!(can.contains(name), "{name} has something now");
    }
    assert!(!can.contains("QEST-B"), "one for later isn't now");
}

/// A to-do a session on another machine says now, as the to-do
/// daemon serves one: its owner's session is the id `sayer` holds
/// after its first slash, since the daemon writes `of` from the
/// owner's address, a slash and that session (modules/to-do's
/// acts.rs). Laid with a session of its own, each record here was one
/// the daemon can't write (a council, 2026-12-14). A case that hands
/// a sayer of another shape, or an owner by another address, lays
/// what another writer might. Nothing in this crate reads the owner's
/// session: it's laid so each record is whole as the daemon writes it.
fn said_elsewhere(quest: &str, sayer: &str, owner: &str) -> Value {
    let session = sayer.split_once('/').map_or("", |(_, id)| id);
    json!({"state": "now", "far": true, "of": sayer,
        "item": {"quest": quest, "owner": {"address": owner, "session": session}}})
}

/// Whether a session wanting an action reads as waiting on Joel, as
/// the rows ask it. Asked of the set of names alone, a sayer's
/// address read as counting for its sayer and nobody else, where
/// every session that owned a folder or a quest of those letters
/// was his too (a council, 2026-12-14). It says no id of its own, so
/// it's never the session that said a to-do elsewhere.
fn waits(can: &JoelCan, owns: &[&str], addresses: &[&str]) -> bool {
    let presence = json!({"wants": {"kind": "action"}, "owns": owns, "addresses": addresses});
    asks_joel(Some(&presence), false, can)
}

/// Whether a session wanting an action, that has `quest` loaded,
/// owns nothing and goes by an address nobody counts for, reads as
/// waiting on Joel.
fn waits_on(can: &JoelCan, quest: &str) -> bool {
    let presence = json!({"wants": {"kind": "action"}, "addresses": ["P"],
        "questInfo": {"id": quest}});
    asks_joel(Some(&presence), false, can)
}

/// Whether the session pi knows by `id`, wanting an action, owning
/// nothing, with no quest loaded and listing `addresses`, reads as
/// waiting on Joel.
fn waits_as(can: &JoelCan, id: &str, addresses: &[&str]) -> bool {
    let presence = json!({"wants": {"kind": "action"}, "session": id,
        "addresses": addresses});
    asks_joel(Some(&presence), false, can)
}

#[test]
fn a_to_do_said_elsewhere_counts_for_the_session_that_said_it_and_the_quest_it_keeps_as_loaded() {
    let records = [
        said_elsewhere("REEF02", "REEF02/s-reef02", "REEF02"),
        said_elsewhere("QEST-20261106-reef01", "REEF01/s-reef01", "REEF01"),
        said_elsewhere("QEST-20261107-HARBOR", "SKIFF1/s-skiff1", "SKIFF1"),
        said_elsewhere("QEST-20261108-KELP01", "TERN01/s-tern01", "OSPREY"),
        said_elsewhere("QEST-20261110-SHOAL1", "SHOAL1", "SHOAL1"),
        said_elsewhere("QEST-20261119-PIER01", "SKIFF2/a/b", "SKIFF2"),
        said_elsewhere("reef03", "REEF03/s-reef03", "REEF03"),
    ];
    let can = JoelCan::from_to_dos(&records);
    let owning = |name: &str| waits(&can, &[name], &["P"]);
    let going_by = |name: &str| waits(&can, &[], &[name]);
    let loading = |quest: &str| waits_on(&can, quest);
    for (name, id) in [
        ("REEF01", "s-reef01"),
        ("REEF02", "s-reef02"),
        ("SKIFF1", "s-skiff1"),
        ("TERN01", "s-tern01"),
        ("SKIFF2", "a/b"),
        ("REEF03", "s-reef03"),
    ] {
        assert!(
            waits_as(&can, id, &["P"]) && waits_as(&can, id, &[name]),
            "the session pi knows by {id}, which says a to-do elsewhere, has something \
             now whatever address it lists first"
        );
        assert!(
            !waits_as(&can, "s-another", &[name]),
            "a session that lists {name} first and didn't say the to-do has nothing: \
             {name} is the address its sayer's record goes by, which is its quest's \
             as often as its own, and every session of that quest lists it first"
        );
    }
    for id in ["SHOAL1", ""] {
        assert!(
            !waits_as(&can, id, &["SHOAL1"]),
            "a to-do whose sayer is written with no session after its address counts \
             for no session, one that says {id:?} for its id among them"
        );
    }
    for name in ["REEF01", "SKIFF1", "TERN01", "SHOAL1", "SKIFF2", "REEF03"] {
        assert!(
            !loading(name),
            "a session that has a quest spelt {name} loaded has nothing of the to-do a \
             session elsewhere says by that address, which keeps no quest of those letters"
        );
    }
    assert!(
        loading("reef03") && !going_by("reef03") && !owning("reef03"),
        "a quest minted bare in small letters, which REEF03 keeps and says a to-do on, \
         counts for the session that has it loaded and for none that goes by an \
         address of those letters or owns a name of them"
    );
    for name in [
        "REEF01", "REEF02", "SKIFF1", "TERN01", "SHOAL1", "SKIFF2", "REEF03",
    ] {
        assert!(
            !going_by(name),
            "a session that goes by {name} and says no id of its own has nothing of the \
             to-do a session elsewhere says by that address"
        );
        assert!(
            !owning(name),
            "a session that owns a folder or a quest named {name}, and goes by another \
             address, has nothing of the to-do a session elsewhere says by that address"
        );
    }
    for quest in ["QEST-20261106-reef01", "QEST-20261110-SHOAL1", "REEF02"] {
        assert!(
            loading(quest),
            "a session that has {quest} loaded has something now, its keeper having said \
             the to-do"
        );
        assert!(
            !owning(quest),
            "a session that owns a name spelt {quest}, a folder's as it may be, and has \
             that quest not loaded has nothing of a to-do its keeper says elsewhere"
        );
    }
    for name in [
        "QEST-20261107-HARBOR",
        "HARBOR",
        "QEST-20261108-KELP01",
        "KELP01",
        "QEST-20261119-PIER01",
        "PIER01",
    ] {
        assert!(
            !owning(name) && !going_by(name) && !loading(name),
            "{name} is a quest a session elsewhere named that isn't its own, and has nothing"
        );
    }
    assert!(
        !owning("OSPREY") && !going_by("OSPREY"),
        "an owner's address the sayer doesn't go by has nothing: its sayer alone is counted"
    );
}

#[test]
fn a_quest_kept_elsewhere_counts_by_the_quest_a_session_reads_as_loaded() {
    let quest = "QEST-20261122-BARN01";
    let can = JoelCan::from_to_dos(&[said_elsewhere(quest, "BARN01/s", "BARN01")]);
    let other = "QEST-20261122-OTHER1";
    let presences = [
        (json!({"questInfo": {"id": quest}}), true),
        (json!({"quest": quest}), true),
        (json!({"questInfo": {"id": quest}, "quest": other}), true),
        (json!({"questInfo": {"id": other}, "quest": quest}), false),
        (json!({"questInfo": {"id": 7}, "quest": quest}), true),
        (
            json!({"questInfo": {"id": other}, "owns": [quest, "BARN01"]}),
            false,
        ),
        (json!({"owns": [quest, "BARN01"]}), false),
        (json!({"questInfo": {"id": ""}, "quest": quest}), false),
    ];
    for (mut presence, wanted) in presences {
        presence["wants"] = json!({"kind": "action"});
        presence["addresses"] = json!(["P"]);
        let record = json!({"presence": presence});
        let presence = &record["presence"];
        assert_eq!(
            Session(&record).quest() == quest,
            wanted,
            "the case itself: whether {presence} reads as having {quest} loaded"
        );
        assert_eq!(
            asks_joel(Some(presence), false, &can),
            wanted,
            "a quest its keeper says a to-do on elsewhere counts for a session exactly \
             where that session reads as having it loaded, which {presence} was weighed \
             otherwise than"
        );
    }
}

#[test]
fn a_quests_keeper_is_folded_as_addresses_are() {
    let quest = "QEST-20261125-\u{17f}KIFF3";
    let folders = JoelCan::from_to_dos(&[json!({"state": "now", "item": {"quest": quest}})]);
    assert!(
        !waits(&folders, &[], &["SKIFF3"]) && !waits(&folders, &["SKIFF3"], &["P"]),
        "a quest whose last part bears a long s isn't kept by SKIFF3, which only \
         capitals beyond an address's own letters make of it, so a session of that \
         name has nothing of the folder's to-do"
    );
    let said = JoelCan::from_to_dos(&[said_elsewhere(quest, "SKIFF3/s", "SKIFF3")]);
    assert!(
        !waits_on(&said, quest) && !waits(&said, &[quest], &["P"]),
        "a sayer that goes by SKIFF3 doesn't keep a quest whose last part bears a long \
         s, so no session of that quest has anything of the to-do it says"
    );
}

#[test]
fn a_to_do_said_elsewhere_counts_for_no_quest_its_sayer_doesnt_keep() {
    let records = [
        json!({"state": "now", "far": true,
            "item": {"quest": "QEST-20261111-DULSE1", "owner": {"address": "DULSE1"}}}),
        said_elsewhere("QEST-20261109-WRACK1", "/s-wrack1", ""),
        said_elsewhere("QEST-20261113-KELP02", "kelp02/s-kelp02", "kelp02"),
        said_elsewhere(
            "QEST-20261114-ROCK01",
            "QEST-20261107-HARBOR/s-rock01",
            "ROCK01",
        ),
        said_elsewhere("QEST-20261115-EBB001", "DRIFT1/", "DRIFT1"),
        said_elsewhere("QEST-20261120-A_B", "A_B/s-a_b", "A_B"),
    ];
    let can = JoelCan::from_to_dos(&records);
    let owning = |name: &str| waits(&can, &[name], &["P"]);
    let going_by = |name: &str| waits(&can, &[], &[name]);
    for quest in [
        "QEST-20261111-DULSE1",
        "QEST-20261109-WRACK1",
        "QEST-20261113-KELP02",
        "QEST-20261114-ROCK01",
        "QEST-20261107-HARBOR",
        "QEST-20261115-EBB001",
        "QEST-20261120-A_B",
        "kelp02",
        "DRIFT1",
        "A_B",
    ] {
        assert!(
            !waits_on(&can, quest),
            "a session that has {quest} loaded has nothing: no to-do here is said by a \
             session that keeps the quest it names"
        );
    }
    assert!(
        waits_as(&can, "s-kelp02", &["P"]) && !going_by("kelp02") && !owning("kelp02"),
        "the session pi knows by s-kelp02 has something now by the to-do it says \
         elsewhere, and one that only goes by kelp02 or owns a name of those letters \
         has nothing"
    );
    assert!(
        !waits_as(&can, "", &["DRIFT1"]) && !going_by("DRIFT1") && !owning("DRIFT1"),
        "a to-do DRIFT1 says with no session after its address counts for no session, \
         one that says no id and goes by DRIFT1 among them"
    );
    for id in ["s-wrack1", "s-rock01", "s-a_b"] {
        assert!(
            !waits_as(&can, id, &["P"]),
            "the session pi knows by {id} has nothing of a to-do whose sayer is written \
             with no address of an address's shape before it: the to-do daemon names \
             nobody for such a one, and a done on it could be told to nobody"
        );
    }
    for name in ["QEST-20261120-A_B", "A_B"] {
        assert!(
            !owning(name) && !going_by(name),
            "{name} has nothing of a to-do whose sayer's letters match its quest's last \
             part and are in no address's shape: such a sayer keeps nothing"
        );
    }
    for name in ["QEST-20261109-WRACK1", "WRACK1", ""] {
        assert!(
            !owning(name) && !going_by(name),
            "{name:?} was said by a session that gives no address, and has nothing"
        );
    }
    for name in ["QEST-20261111-DULSE1", "DULSE1"] {
        assert!(
            !owning(name) && !going_by(name),
            "{name} was said elsewhere by a session nobody can name, and has nothing"
        );
    }
    for name in ["QEST-20261113-KELP02", "KELP02"] {
        assert!(
            !owning(name) && !going_by(name),
            "{name} is kept by an address in capitals, which a sayer in small letters \
             doesn't go by, and has nothing"
        );
    }
    for name in ["QEST-20261114-ROCK01", "ROCK01", "QEST-20261107-HARBOR"] {
        assert!(
            !owning(name) && !going_by(name),
            "{name} has nothing of a to-do whose sayer gave a quest's name for an address"
        );
    }
    for name in ["QEST-20261115-EBB001", "EBB001"] {
        assert!(
            !owning(name) && !going_by(name),
            "{name} is a quest its sayer doesn't keep, said with no name after the \
             address, and has nothing"
        );
    }
}

#[test]
fn a_to_do_said_elsewhere_counts_by_the_id_of_the_session_that_said_it_whatever_it_lists() {
    let can = JoelCan::from_to_dos(&[
        said_elsewhere("QEST-20261107-HARBOR", "SKIFF1/s-skiff1", "SKIFF1"),
        json!({"state": "now",
            "item": {"quest": "QEST-20261129-QUAY01", "owner": {"address": "GANNET"}}}),
    ]);
    // A presence lists its quest's address first and its own last, so
    // every session of a quest lists the same first: SKIFF1 here.
    let sessions = [
        ("s-skiff1", json!(["SKIFF1"]), true),
        ("s-skiff1", json!(["SKIFF1", "OWN001"]), true),
        ("s-skiff1", json!(["P"]), true),
        ("s-skiff1", json!([]), true),
        ("s-skiff1", Value::Null, true),
        ("s-skiff2", json!(["SKIFF1"]), false),
        ("s-skiff2", json!(["SKIFF1", "OWN002"]), false),
        ("s-skiff2", json!(["OWN002", "SKIFF1"]), false),
        ("S-SKIFF1", json!(["SKIFF1"]), false),
        ("SKIFF1", json!(["SKIFF1"]), false),
        ("SKIFF1/s-skiff1", json!(["SKIFF1"]), false),
        ("", json!(["SKIFF1"]), false),
        ("s-skiff2", json!(["P", "GANNET"]), true),
    ];
    let said = sessions.map(|(id, addresses, wanted)| (json!(id), addresses, id, wanted));
    // What says no id: no text, and none at all.
    let unsaid = [json!(7), json!(["s-skiff1"]), Value::Null];
    let unsaid = unsaid.map(|session| (session, json!(["SKIFF1"]), "", false));
    for (session, addresses, id, wanted) in said.into_iter().chain(unsaid) {
        let record = json!({"presence": {"wants": {"kind": "action"},
            "session": session, "addresses": addresses}});
        let presence = &record["presence"];
        assert_eq!(
            Session(&record).id(),
            id,
            "the case itself: the id pi knows the session of {presence} by"
        );
        assert_eq!(
            asks_joel(Some(presence), false, &can),
            wanted,
            "a to-do the session s-skiff1 says elsewhere counts for the session of \
             that id and no other that lists its address, and one of the folder's \
             that GANNET owns for any that lists GANNET, which {presence} was \
             weighed otherwise than"
        );
    }
}

#[test]
fn a_to_do_said_elsewhere_by_its_quests_keeper_counts_for_each_session_with_the_quest_loaded() {
    // The usual shape: a record goes by its sayer's first address, its
    // quest's, and the to-do daemon lays one only for the quest its sayer
    // has loaded, so the sayer keeps the quest it names.
    let quest = "QEST-20261107-SKIFF1";
    let far = JoelCan::from_to_dos(&[said_elsewhere(quest, "SKIFF1/s-skiff1", "SKIFF1")]);
    let own = JoelCan::from_to_dos(&[json!({"state": "now", "item": {"quest": quest}})]);
    let asked = |can: &JoelCan, id: &str, loaded: Option<&str>| {
        let mut presence = json!({"wants": {"kind": "action"}, "session": id,
            "addresses": ["SKIFF1", "OWN002"]});
        if let Some(loaded) = loaded {
            presence["questInfo"] = json!({"id": loaded});
        }
        asks_joel(Some(&presence), false, can)
    };
    let asks = |id: &str, loaded: Option<&str>| asked(&far, id, loaded);
    assert!(
        asked(&own, "s-skiff2", Some(quest)) && asked(&own, "s-skiff2", None),
        "a to-do of the folder's own didn't count for a session of its quest, loaded or \
         listed, which the keeper's said elsewhere is held against"
    );
    assert!(
        asks("s-skiff1", Some(quest)),
        "the session that said a to-do elsewhere wasn't read as waiting on Joel for it"
    );
    assert!(
        asks("s-skiff2", Some(quest)),
        "a session with the quest loaded that its keeper says a to-do on elsewhere wasn't \
         read as waiting on Joel, where each is for a to-do of the folder's own"
    );
    assert!(
        !asks("s-skiff2", None),
        "a session that lists the sayer's address, with no quest loaded, was read as \
         waiting on Joel for a to-do it didn't say"
    );
    assert!(
        !asks("s-skiff2", Some("QEST-20261107-HARBOR")),
        "a session with another quest loaded was read as waiting on Joel for a to-do on \
         a quest it hasn't"
    );
}

#[test]
fn reading_the_to_dos_gives_the_journal_one_line_for_a_sayer_of_two_nows_naming_no_session() {
    let records = [
        said_elsewhere("QEST-20261115-EBB001", "DRIFT1/", "DRIFT1"),
        said_elsewhere("QEST-20261107-SKIFF1", "SKIFF1/s-skiff1", "SKIFF1"),
        json!({"state": "later", "far": true, "of": "LATER1/"}),
        json!({"state": "now", "item": {"quest": "QEST-20261106-REEF01"}}),
        said_elsewhere("QEST-20261116-EBB002", "DRIFT1/", "DRIFT1"),
    ];
    let mut said = HashSet::new();
    let (can, lines) = JoelCan::read_to_dos(&records, &mut said);
    assert_eq!(
        lines.len(),
        1,
        "reading five records, one sayer of two now that names no session, gave the \
         journal other than one line: {lines:?}"
    );
    assert!(
        lines[0].contains("\"DRIFT1/\""),
        "the journal's line names another sayer than the one that named no session: {lines:?}"
    );
    assert!(
        can.said_by("s-skiff1") && can.contains("REEF01"),
        "reading the records with one naming no session dropped a sayer or a folder's own"
    );
    let (_, again) = JoelCan::read_to_dos(&records, &mut said);
    assert_eq!(
        again,
        Vec::<String>::new(),
        "a second reading of the same records said their unnamed sayer again"
    );
}

#[test]
fn the_sayers_said_are_kept_behind_one_lock_for_the_daemons_whole_run() {
    assert!(
        std::ptr::eq(JoelCan::said(), JoelCan::said()),
        "asked twice, the sayers already said were kept in two places, so a line said \
         once a run would be said at every reading"
    );
    let kept = Mutex::default();
    let records = [said_elsewhere("QEST-20261115-EBB001", "DRIFT1/", "DRIFT1")];
    let (_, first) = JoelCan::said_with(&records, &kept);
    let (_, again) = JoelCan::said_with(&records, &kept);
    assert_eq!(
        (first.len(), again.len()),
        (1, 0),
        "two readings behind one lock didn't say an unnamed sayer once and no more: \
         {first:?} then {again:?}"
    );
}

#[test]
fn a_mark_of_being_said_elsewhere_stands_whatever_the_other_mark_holds() {
    let records = [
        json!({"state": "now", "far": true, "of": null,
            "item": {"quest": "QEST-20261127-EEL001", "owner": {"address": "PIKE01"}}}),
        json!({"state": "now", "far": false, "of": "WINKLE/s-winkle",
            "item": {"quest": "QEST-20261128-SPRAT1", "owner": {"address": "SPRAT1"}}}),
    ];
    let can = JoelCan::from_to_dos(&records);
    let owning = |name: &str| waits(&can, &[name], &["P"]);
    let going_by = |name: &str| waits(&can, &[], &[name]);
    for name in ["QEST-20261127-EEL001", "EEL001", "PIKE01"] {
        assert!(
            !owning(name) && !going_by(name) && !waits_on(&can, name),
            "{name} has nothing by a record marked as said elsewhere whose sayer is \
             null: the mark stands, nobody can be named for it, and it isn't taken for \
             the folder's own"
        );
    }
    assert!(
        waits_as(&can, "s-winkle", &["P"]) && !going_by("WINKLE"),
        "a record that names s-winkle of WINKLE as its sayer is said elsewhere, and \
         counts for that session alone, though its other mark says it isn't"
    );
    for name in ["QEST-20261128-SPRAT1", "SPRAT1"] {
        assert!(
            !owning(name) && !going_by(name) && !waits_on(&can, name),
            "{name} has nothing by a record that names a sayer who doesn't keep its \
             quest, though its other mark says it isn't said elsewhere: taken for the \
             folder's own on that word, it would count for every session of the quest"
        );
    }
}

#[test]
fn a_to_do_is_said_elsewhere_by_either_mark_in_whatever_shape() {
    let records = [
        json!({"state": "now", "of": "LAVER1/s-laver1",
            "item": {"quest": "QEST-20261112-NORI01", "owner": {"address": "LAVER1"}}}),
        json!({"state": "now", "far": false,
            "item": {"quest": "QEST-20261116-TIDE01", "owner": {"address": "GULL01"}}}),
        json!({"state": "now", "of": 7,
            "item": {"quest": "QEST-20261117-CRAB01", "owner": {"address": "CRAB01"}}}),
        json!({"state": "now", "far": "true",
            "item": {"quest": "QEST-20261118-MOLE01", "owner": {"address": "MOLE01"}}}),
        json!({"state": "now", "item": {"quest": ""}}),
        json!({"state": "now", "of": null,
            "item": {"quest": "QEST-20261123-WHELK1", "owner": {"address": "CONCH1"}}}),
        json!({"state": "now", "far": null,
            "item": {"quest": "QEST-20261124-LIMPET", "owner": {"address": "MUSSEL"}}}),
        json!({"state": "now", "far": null, "of": "COCKLE/s-cockle",
            "item": {"quest": "QEST-20261126-PRAWN1", "owner": {"address": "PRAWN1"}}}),
    ];
    let can = JoelCan::from_to_dos(&records);
    let owning = |name: &str| waits(&can, &[name], &["P"]);
    let going_by = |name: &str| waits(&can, &[], &[name]);
    assert!(
        waits_as(&can, "s-laver1", &["P"]) && !going_by("LAVER1") && !owning("LAVER1"),
        "the session pi knows by s-laver1 has something now by a record that names it \
         as sayer and bears no other mark, and one that only goes by LAVER1 or owns \
         that name has nothing"
    );
    for name in ["QEST-20261112-NORI01", "NORI01"] {
        assert!(
            !owning(name) && !going_by(name),
            "{name} isn't its sayer's own on a record that names a sayer and bears no mark \
             of being said elsewhere, as a to-do daemon before that mark writes, and has \
             nothing"
        );
    }
    assert!(
        !owning(""),
        "a to-do of the folder's that names no quest counts for no name, and a session \
         that owns a name of no letters has nothing"
    );
    for name in ["QEST-20261116-TIDE01", "TIDE01", "GULL01"] {
        assert!(
            owning(name),
            "a session that owns {name} has something now by a record marked as not said \
             elsewhere, which is the folder's own"
        );
    }
    for name in ["TIDE01", "GULL01"] {
        assert!(
            going_by(name),
            "a session that goes by {name} has something now by a record marked as not \
             said elsewhere, whose quest's keeper and whose owner both count"
        );
    }
    for name in [
        "QEST-20261123-WHELK1",
        "WHELK1",
        "CONCH1",
        "QEST-20261124-LIMPET",
        "LIMPET",
        "MUSSEL",
    ] {
        assert!(
            owning(name),
            "a session that owns {name} has something now by a record whose mark of \
             being said elsewhere is null, which is a mark not laid: the folder's own"
        );
    }
    assert!(
        waits_as(&can, "s-cockle", &["P"])
            && !going_by("COCKLE")
            && !owning("QEST-20261126-PRAWN1")
            && !going_by("PRAWN1"),
        "a record that names s-cockle of COCKLE as its sayer beside a mark that is null \
         is said elsewhere all the same: it counts for the session that said it, and \
         not for a quest that sayer doesn't keep or for its owner"
    );
    for name in [
        "QEST-20261117-CRAB01",
        "CRAB01",
        "QEST-20261118-MOLE01",
        "MOLE01",
    ] {
        assert!(
            !owning(name) && !going_by(name),
            "{name} has nothing by a record whose mark of being said elsewhere is in no \
             shape that is read: it names no sayer, and isn't taken for the folder's own"
        );
    }
}

#[test]
fn a_question_is_joels_whoever_carries_its_session() {
    let asked = |orchestrator: Value| {
        let presence = json!({"wants": {"kind": "question"}, "addresses": ["P"],
            "orchestratedBy": orchestrator});
        asks_joel(Some(&presence), false, &can(&[]))
    };
    assert!(asked(Value::Null), "an orchestrator's own");
    assert!(asked(json!("P")), "one orchestrating itself");
    assert!(
        asked(json!("O")),
        "one another orchestrates, its question his all the same"
    );
}

#[test]
fn a_yes_or_a_stuck_run_is_always_joels_and_no_want_never() {
    let yes = json!({"wants": {"kind": "approval"}, "orchestratedBy": "O"});
    assert!(
        asks_joel(Some(&yes), false, &can(&[])),
        "a yes is always Joel's"
    );
    let stuck = json!({"wants": {"kind": "blocked"}, "orchestratedBy": "O"});
    assert!(
        asks_joel(Some(&stuck), false, &can(&[])),
        "as is a run stuck"
    );
    assert!(
        !asks_joel(Some(&json!({"wants": null})), false, &can(&[])),
        "no want asks nothing"
    );
    assert!(
        !asks_joel(None, false, &can(&["P"])),
        "no record asks nothing"
    );
}

#[test]
fn a_look_asking_nothing_back_only_shows_joel_something() {
    // The shell's cases too (its tests/session-row.qml), so neither
    // reading parts from the other unseen.
    let cases: Vec<Value> = serde_json::from_str(include_str!("../../tests/only-shows.json"))
        .expect("the table of cases reads as JSON");
    assert!(
        cases.len() >= 8 && cases.iter().any(|case| case["shows"] == true),
        "the table holds its cases: {}",
        cases.len()
    );
    for case in &cases {
        assert_eq!(
            Value::Bool(only_shows(&case["wants"])),
            case["shows"],
            "{}",
            case["why"]
        );
    }
}

#[test]
fn a_secret_asked_for_is_never_joels_here_whoever_asks_it() {
    // The want as mycelium's node reads it (src/node/secret_asks.rs).
    let wants = json!({"kind": "secret-ask", "id": "secret-ask@2026-12-04T21:00:00Z",
        "since": "2026-12-04T21:00:00Z", "said": "a secret for gh",
        "asked": r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#});
    let leading = json!({"wants": wants, "addresses": ["P"], "owns": ["QEST-A"]});
    assert!(
        !asks_joel(Some(&leading), false, &can(&["P", "QEST-A"])),
        "an orchestrator's own, with something he can do now, still isn't asked here"
    );
    let led = json!({"wants": wants, "addresses": ["P"], "orchestratedBy": "O"});
    assert!(
        !asks_joel(Some(&led), false, &can(&["P"])),
        "nor is one another leads, with something of its own he can do now"
    );
    let unknown = json!({"wants": {"kind": "secret_ask"}, "addresses": ["P"]});
    assert!(
        asks_joel(Some(&unknown), false, &can(&[])),
        "a kind named nowhere here, this one misspelt, is still his"
    );
}

/// What a rehearsal asks is none of his: one whose row says the word,
/// its want saying it too, asks him nothing, so its row never stands
/// as needing him (a rehearsal's row stood 58 seconds on his list,
/// 2026-12-17). Where only one of the two says it, or both say it of
/// a yes, it is his as ever: a disagreement shows the row.
#[test]
fn what_a_rehearsal_asks_is_not_his_and_a_disagreement_is() {
    let question = json!({"kind": "question", "said": "Which tide?"});
    let mut marked = question.clone();
    marked["rehearsal"] = json!(true);
    let mut yes = marked.clone();
    yes["kind"] = json!("approval");
    let asks = |wants: &Value, started: bool| {
        let presence = json!({"wants": wants, "addresses": ["P"]});
        let mut row = json!({"standing": "running", "presence": presence});
        if started {
            row["rehearsal"] = json!(true);
        }
        let by_the_row = Session(&row).asks(&can(&[]));
        assert_eq!(
            asks_joel(row.get("presence"), started, &can(&[])),
            by_the_row,
            "a session's row and its presence are judged apart"
        );
        by_the_row
    };
    assert!(!asks(&marked, true), "a rehearsal's ask is his");
    assert_eq!(
        [
            asks(&question, false),
            asks(&question, true),
            asks(&marked, false),
            asks(&yes, true)
        ],
        [true; 4],
        "an ask of his, or one the two words disagree over, isn't his, as (no word, the \
         row's alone, the want's alone, both of a yes)"
    );
}
