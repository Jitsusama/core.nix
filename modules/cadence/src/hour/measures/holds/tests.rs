//! The holds measure: which holds still live, and which an ask dates.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use serde_json::Value;

use super::super::slipped::{at, list};
use super::*;

const NOW: i64 = 1_795_600_000;

fn id(short: &str, ago: i64, from: &str) -> String {
    format!("{}-{from}-1-{short}", (NOW - ago) * 1000)
}

fn sent(short: &str, ago: i64, from: &str, intent: &str) -> Message {
    Message {
        v: 1,
        id: id(short, ago, from),
        at: at(NOW - ago),
        from: from.to_owned(),
        to: vec!["#machine".to_owned()],
        intent: intent.to_owned(),
        text: format!("{from}: hold {short}\nuntil its fix is live"),
        pid: 1,
        re: None,
        supersedes: None,
        ends_hold: false,
    }
}

fn hold(short: &str, ago: i64) -> Message {
    sent(short, ago, "HOLDER", "hold")
}

/// The short ids a measure names, in order.
fn named(m: &Measure) -> Vec<&str> {
    m.behind.iter().map(|line| &line[1..9]).collect()
}

fn ask(hold: &str, expected: Option<i64>) -> Value {
    serde_json::json!({
        "at": at(NOW - 3000), "words": "end it", "owner": "HOLDER",
        "hold": hold, "expected": expected.map(at),
    })
}

/// On 24 November a hold on tree cuts held for hours with no ask dating
/// the fix that would end it, while another was dated.
#[test]
fn a_live_hold_no_ask_dates_is_past_its_target_and_named() {
    let dating = serde_json::json!({
        "at": at(NOW - 600), "words": "end the cargo hold", "owner": "ZZ9ZZ9",
        "hold": "0000000b", "expected": at(NOW + 1200),
    });
    let all = [
        sent("0000000c", 600, "16V6F4", "hold"),
        sent("0000000a", 3000, "AE2502BA", "hold"),
        sent("0000000b", 900, "ZZ9ZZ9", "hold"),
    ];
    let m = holds(&all, &list(&[dating]), NOW);
    assert!((m.now - 2.0).abs() < 0.5, "two undated, got {}", m.now);
    assert!(
        m.past().is_some(),
        "an undated hold isn't past its target of 0"
    );
    assert_eq!(
        m.behind,
        [
            "[0000000a] AE2502BA: hold 0000000a until its fix is live · AE2502BA",
            "[0000000c] 16V6F4: hold 0000000c until its fix is live · 16V6F4"
        ],
        "the undated holds weren't named oldest first by id, words and holder"
    );
    assert_eq!(m.owner, "AE2502BA", "the oldest undated hold's holder");
}

#[test]
fn a_hold_ends_only_as_the_harness_ends_one() {
    let mut ending = sent("e0000001", 60, "WCJQSG", "fyi");
    ending.re = Some(id("0000000a", 900, "HOLDER"));
    ending.ends_hold = true;
    let mut answered = sent("e0000002", 60, "16V6F4", "fyi");
    answered.re = Some(id("0000000b", 900, "HOLDER"));
    let mut own = sent("e0000003", 60, "HOLDER", "fyi");
    own.re = Some(id("0000000f", 900, "HOLDER"));
    let mut replacing = hold("0000000d", 300);
    replacing.supersedes = Some(id("0000000c", 1800, "HOLDER"));
    let mut stranger = sent("0000000j", 100, "OTHER", "hold");
    stranger.supersedes = Some(id("0000000g", 1200, "HOLDER"));
    let mut unstamped = hold("0000000i", 600);
    unstamped.at = String::new();
    let all = [
        hold("0000000a", 900),
        hold("0000000b", 900),
        hold("0000000c", 1800),
        hold("0000000e", LASTS + 60),
        hold("0000000f", 900),
        hold("0000000g", 1200),
        hold("0000000h", LASTS - 60),
        unstamped,
        replacing,
        stranger,
        ending,
        answered,
        own,
    ];
    assert_eq!(
        named(&holds(&all, "", NOW)),
        [
            "0000000h", "0000000g", "0000000b", "0000000i", "0000000d", "0000000j"
        ],
        "a hold ended by another's plain answer or replacement, or one live counted wrong"
    );
}

#[test]
fn only_an_open_asks_latest_line_with_a_date_to_come_dates_its_hold() {
    let soon = Some(NOW + 600);
    let both = [hold("0000000a", 600), hold("0000000b", 60)];
    let moved = list(&[ask("0000000a", soon), ask("0000000b", soon)]);
    assert_eq!(
        named(&holds(&both, &moved, NOW)),
        ["0000000a"],
        "the hold the ask moved off still read as dated, or the one it moved to didn't"
    );
    let one = [hold("0000000a", 600)];
    let mut landed = ask("0000000a", soon);
    landed["landed"] = at(NOW - 60).into();
    let mut closed = ask("0000000a", soon);
    closed["closed"] = "put down".into();
    for (asks, why) in [
        (
            list(&[ask("0000000a", soon), ask("0000000a", None)]),
            "its date dropped",
        ),
        (list(&[ask("0000000a", Some(NOW - 60))]), "its date passed"),
        (list(&[landed]), "landed"),
        (list(&[closed]), "closed"),
    ] {
        let m = holds(&one, &asks, NOW);
        assert!(
            (m.now - 1.0).abs() < 0.5,
            "an ask {why} still dated its hold"
        );
    }
    assert_eq!(
        holds(&[], "", NOW).owner,
        OWNER,
        "with no undated hold, velocity answers for the measure"
    );
}

#[test]
fn an_end_and_a_replacement_are_read_by_their_names_on_the_wire() {
    let text = r#"{"v":1,"id":"1-A-1-aa","at":"","from":"A","to":[],"intent":"fyi",
        "text":"over","pid":1,"re":"0-H-1-bb","endsHold":true,"supersedes":"0-H-1-cc"}"#;
    let read: Message = serde_json::from_str(text).expect("the harness's message reads");
    assert!(read.ends_hold, "endsHold wasn't read");
    assert_eq!(
        read.supersedes.as_deref(),
        Some("0-H-1-cc"),
        "supersedes wasn't read"
    );
    let written = serde_json::to_string(&sent("0000000a", 0, "A", "fyi")).expect("it writes");
    assert!(
        !written.contains("endsHold") && !written.contains("supersedes"),
        "a message that ends and replaces nothing said so: {written}"
    );
}

#[test]
fn the_hour_reads_holds_from_the_mesh_and_says_when_there_is_none() {
    let home = tempfile::tempdir().expect("a folder");
    let lost = read(home.path(), "", NOW);
    assert!(
        lost.past().is_some() && lost.owner == KEEPER,
        "a mesh it couldn't read read as no holds undated"
    );
    let folder = home
        .path()
        .join("pi/agentic-harness.pi/mesh-workflow/messages");
    fs::create_dir_all(&folder).expect("the messages folder");
    let on = sent("0000000a", 60, "AE2502BA", "hold");
    let file = folder.join(format!("{}.json", on.id));
    fs::write(file, serde_json::to_string(&on).expect("it writes")).expect("it lands");
    assert_eq!(
        named(&read(home.path(), "", NOW)),
        ["0000000a"],
        "the hold on disk wasn't read"
    );
    let dating = list(&[ask("0000000a", Some(NOW + 600))]);
    let m = read(home.path(), &dating, NOW);
    assert!(m.now < 0.5, "a dated hold on disk counted: {:?}", m.behind);
    // One there that can't be read is no more read than one missing, so
    // closes no holder's ask (#7532's whole round, F63). Run as root, the
    // lock doesn't hold, so there's nothing to read as unreadable.
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o000)).expect("it locks");
    let holds = fs::read_dir(&folder).is_err();
    let locked = read(home.path(), "", NOW);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).expect("it unlocks");
    assert!(
        !holds
            || (locked.past().is_some()
                && locked.owner == KEEPER
                && locked.behind.len() == 1
                && !locked.behind[0].contains(" · ")),
        "a mesh folder it couldn't read read as no holds, or named a holder: {:?}",
        locked.behind
    );
}

/// On 29 November the hour counted the two holds Joel's safe word had
/// put on a quest, which only he resumes, as undated, and asked a cell
/// for a fix no cell can date. The harness sends each as `PINEAPPLE`
/// (its pineapple `HOLD_SENDER`), written out here so a wrong address
/// in the code fails.
#[test]
fn a_stops_hold_is_parked_only_while_kept_for_a_standing_stop() {
    let all = [
        sent("0000000a", 900, "PINEAPPLE", "hold"),
        sent("0000000b", 300, "16V6F4", "hold"),
        sent("0000000c", 200, "PINEAPPLE", "hold"),
    ];
    let parked: BTreeSet<String> = ["0000000a".to_owned(), "0000000b".to_owned()].into();
    let m = holds_while(&all, "", NOW, &parked);
    assert_eq!(
        named(&m),
        ["0000000b", "0000000c"],
        "a standing stop's hold was named undated, or a hold no standing stop keeps, or \
         one not sent as the harness's, was parked"
    );
    assert_eq!(m.owner, "16V6F4", "a stop's sender answered for the holds");
    // One sent as the harness's that no stop keeps is no cell's to answer
    // as its holder, so the measure's owner answers for it, in its line
    // and as the oldest (#7532's whole round, F52, F54).
    assert!(
        m.behind[1].ends_with(&format!(" · {OWNER}")),
        "a hold no stop keeps was put to the harness's address, which no cell \
         reads: {:?}",
        m.behind
    );
    // Counted, or the owner would be the measure's for none undated
    // (#7532's whole round, F72, F80, F92).
    let unkept = holds_while(&all[2..], "", NOW, &parked);
    assert!(
        unkept.now > 0.5 && unkept.owner == OWNER,
        "the oldest hold, sent as the harness's and kept for no stop, went \
         uncounted or made its address the measure's owner: {:?} {}",
        unkept.behind,
        unkept.owner
    );
    // One naming no sender is no cell's either (F76, F91).
    let nameless = holds_while(&[sent("0000000e", 100, "", "hold")], "", NOW, &parked);
    assert!(
        nameless.owner == OWNER && nameless.behind[0].ends_with(&format!(" · {OWNER}")),
        "a hold naming no sender was owed to nobody: {:?} {}",
        nameless.behind,
        nameless.owner
    );
    let alone = holds_while(&all[..1], "", NOW, &parked);
    assert!(
        alone.now < 0.5 && alone.owner == OWNER,
        "a standing stop's hold alone left the measure past its target, or named an \
         owner: {:?}",
        alone.behind
    );
    // The harness renews a stop's hold by replacing it, as `PINEAPPLE`, and
    // keeps only the new one (#7531's rounds, F3, F33).
    let mut renewal = sent("0000000d", 100, "PINEAPPLE", "hold");
    renewal.supersedes = Some(all[0].id.clone());
    let renewed: BTreeSet<String> = ["0000000d".to_owned()].into();
    let m = holds_while(&[all[0].clone(), renewal], "", NOW, &renewed);
    assert!(
        m.now < 0.5,
        "a renewed stop's replaced hold counted as undated: {:?}",
        m.behind
    );
}

/// A real stop's record names it by its source, and its file by that
/// name made safe, as pineapple's own on 24 November: the notes key on
/// the record's (#7531's whole round, F32, F37, F46).
const FIRST: &str = "github:o/r#1:comment:7";

/// The file `FIRST`'s record is kept in.
const FIRST_FILE: &str = "github-o-r-1-comment-7.json";

/// A scratch state folder holding, as the harness writes them, the
/// `PINEAPPLE` holds `0000000a` and `0000000b` on the mesh, the notes
/// keeping each for stops `FIRST` and `s2`, and pineapple's `.new` sibling
/// of `FIRST`'s record, unresumed, beside them.
fn stopped_home() -> tempfile::TempDir {
    let home = tempfile::tempdir().expect("a folder");
    let mesh = home.path().join("pi/agentic-harness.pi/mesh-workflow");
    for folder in ["messages", "pineapple"] {
        fs::create_dir_all(mesh.join(folder)).expect("a mesh folder");
    }
    for (short, stop, ago) in [("0000000a", FIRST, 120), ("0000000b", "s2", 60)] {
        let on = sent(short, ago, "PINEAPPLE", "hold");
        let file = mesh.join(format!("messages/{}.json", on.id));
        fs::write(file, serde_json::to_string(&on).expect("it writes")).expect("it lands");
        let note = serde_json::json!({
            "stop": stop, "hold": on.id, "to": ["#machine"], "at": 1, "shadow": false,
        });
        let file = format!("pineapple/{}.json", stop.replace([':', '/', '#'], "_"));
        fs::write(mesh.join(file), note.to_string()).expect("a note");
    }
    let stops = home.path().join("pineapple/stops");
    fs::create_dir_all(&stops).expect("the stops folder");
    let sibling = format!(r#"{{"id": "{FIRST}", "shadow": false, "resumed": null}}"#);
    fs::write(stops.join(format!("{FIRST_FILE}.new")), sibling).expect("a sibling");
    home
}

/// On 29 November the hour counted the holds Joel's safe word had put on
/// a quest as undated; then, parked on any one standing stop, a resumed
/// stop's hold left live would have gone unseen (#7531's second round,
/// F16, F21, F22).
#[test]
fn only_a_stop_standing_on_disk_parks_the_hold_kept_for_it() {
    let home = stopped_home();
    let stops = home.path().join("pineapple/stops");
    let held = |first: &str, s2: &str| {
        fs::write(stops.join(FIRST_FILE), first).expect("a stop");
        fs::write(stops.join("s2.json"), s2).expect("a stop");
        named(&read(home.path(), "", NOW))
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    };
    let stands = format!(r#"{{"id": "{FIRST}", "shadow": false, "resumed": null}}"#);
    let stands = stands.as_str();
    let named_by_file = r#"{"shadow": false}"#;
    assert!(
        held(stands, named_by_file).is_empty(),
        "a stop's hold counted while its stop stood, named by its record's id unlike its \
         file's name, or by its file alone"
    );
    let resumed =
        format!(r#"{{"id": "{FIRST}", "shadow": false, "resumed": "2026-11-29T06:00:00Z"}}"#);
    assert_eq!(
        held(&resumed, named_by_file),
        ["0000000a"],
        "a resumed stop's hold left live went unseen while another stop stood, or \
         pineapple's .new sibling of a stop read as one standing"
    );
    assert_eq!(
        held(
            &format!(r#"{{"id": "{FIRST}", "shadow": true}}"#),
            r#"{"id": "s2"}"#
        ),
        ["0000000a", "0000000b"],
        "a shadow stop, which sends no hold, parked one"
    );
    assert_eq!(
        held("not json", named_by_file),
        ["0000000a"],
        "an unread stop parked a hold"
    );
    // Counted, it says why, as it may be one a standing stop keeps
    // (#7532's whole round, F88).
    let unread = read(home.path(), "", NOW).behind;
    assert!(
        unread.len() == 1 && unread[0].contains(UNREAD),
        "a safe word's hold counted with its stop unread didn't say so: {unread:?}"
    );
    let others = holds_read(
        &[sent("0000000f", 100, "16V6F4", "hold")],
        "",
        NOW,
        &BTreeSet::new(),
        true,
    );
    assert!(
        !others.behind[0].contains(UNREAD),
        "a hold no stop could keep said it counted for want of the stops: {:?}",
        others.behind
    );
    fs::write(
        home.path()
            .join("pi/agentic-harness.pi/mesh-workflow/pineapple/s2.json"),
        "not json",
    )
    .expect("a torn note");
    assert_eq!(
        held(stands, named_by_file),
        ["0000000b"],
        "an unread note parked its hold"
    );
    let torn = read(home.path(), "", NOW).behind;
    assert!(
        torn.len() == 1 && torn[0].contains(UNREAD),
        "a safe word's hold counted with its note unread didn't say so: {torn:?}"
    );
}

#[test]
fn a_twin_folded_into_an_ask_doesnt_undate_its_hold() {
    let mut dating = ask("0000000a", Some(NOW + 600));
    dating["id"] = "0a1b2c3d".into();
    let twin = super::super::slipped::twin(&dating, NOW - 60);
    assert!(
        dated(&list(&[dating, twin]), NOW).contains("0000000a"),
        "a twin written after its ask left its hold undated"
    );
}
