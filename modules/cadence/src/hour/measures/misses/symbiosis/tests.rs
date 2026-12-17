//! The cases of the work system's findings count.
//!
//! Long because each way the mesh can move under a reading, and each way
//! a thread's findings, follow-ups and landing notes can come, is a case
//! of its own.

use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use super::super::running::{LASTING, NOT_FETCHED, NOT_TURNED, UNSEEN};
use super::super::{Named, named_in};
use super::*;

/// 12:00 UTC on Sat 21 November 2026, in seconds.
const NOW: i64 = 1_795_262_400;

/// A message `from` sent `ago` seconds before `NOW` to `to`, as `intent`,
/// written here as it was sent.
fn sent(ago: i64, from: &str, intent: &str, to: &[&str], text: &str) -> Posted {
    Posted {
        id: format!("{}-{from}-1-{ago}", (NOW - ago) * 1000),
        from: from.to_owned(),
        to: to.iter().map(|to| (*to).to_owned()).collect(),
        intent: intent.to_owned(),
        text: text.to_owned(),
        written: (NOW - ago) * 1000,
        ..Posted::default()
    }
}

/// `one`, as written here `ago` seconds before `NOW`.
fn written(one: &Posted, ago: i64) -> Posted {
    Posted {
        written: (NOW - ago) * 1000,
        ..one.clone()
    }
}

/// The `found` findings as the hour reads them under `orchestrator`.
fn findings_of(found: Vec<Finding>, orchestrator: &str) -> Findings {
    Findings {
        text: as_misses(&found),
        found,
        unread: None,
        unkept: None,
        orchestrator: orchestrator.to_owned(),
    }
}

/// A finding `from` sent to the group `ago` seconds before `NOW`.
fn finding(ago: i64, from: &str, text: &str) -> Posted {
    sent(ago, from, "finding", &[GROUP], text)
}

/// `one`, answering `re`.
fn answering(one: Posted, re: &Posted) -> Posted {
    Posted {
        re: Some(re.id.clone()),
        ..one
    }
}

/// An fyi `from` sent to the group `ago` seconds before `NOW`, answering `re`.
fn answer(ago: i64, from: &str, text: &str, re: &Posted) -> Posted {
    answering(sent(ago, from, "fyi", &[GROUP], text), re)
}

/// Every address the tests' messages are sent from.
fn known() -> BTreeSet<String> {
    [
        "IKQ63G", "CIJMZQ", "A2VLJN", "WCJQSG", "OSPHT4", "KP0L6A", "CADENCE",
    ]
    .map(str::to_owned)
    .into()
}

/// Whom `one` counts against, P9R1KI where it names none.
fn owned(one: &Posted) -> String {
    super::owner(one, &known()).unwrap_or_else(|| "P9R1KI".to_owned())
}

/// The findings open in `posted` under `orchestrator` alone.
fn open_findings(posted: &[Posted], orchestrator: &str, known: &BTreeSet<String>) -> Vec<Finding> {
    super::open_findings(posted, &orchestrator.into(), known)
}

/// What is kept of `kept` and `opened` under `orchestrator` alone.
fn kept_beside(
    kept: Vec<Posted>,
    opened: Vec<Posted>,
    now_ms: i64,
    known: &BTreeSet<String>,
    orchestrator: &str,
) -> Vec<Posted> {
    super::kept_beside(kept, opened, now_ms, known, &orchestrator.into())
}

#[test]
fn a_finding_counts_against_the_owner_its_opening_names() {
    let cases = [
        // Each as posted on 20 and 21 November.
        (
            "IKQ63G finding for A2VLJN and WCJQSG: the pi host",
            "A2VLJN",
        ),
        ("CIJMZQ, for WCJQSG: the laptop doesn't resolve", "WCJQSG"),
        (
            "IKQ63G, for OSPHT4's spawn work (01793639): a host",
            "OSPHT4",
        ),
        ("IKQ63G finding for WCJQSG (mesh owner): a cell", "WCJQSG"),
        (
            "IKQ63G finding for A2VLJN/WCJQSG: the load is 167",
            "A2VLJN",
        ),
        // Named before the first colon, which here is a time's.
        (
            "IKQ63G, for WCJQSG. At 07:29, one push had waited",
            "WCJQSG",
        ),
        ("For KP0L6A: the node sleeps unsaid", "KP0L6A"),
        // None is named by "for the owner of", a word no cell sends as,
        // a "for" past the colon, or an opening with no colon at all.
        ("IKQ63G, for the owner of the lender lines: x", "P9R1KI"),
        ("IKQ63G finding for GITHUB auth: tokens lapse", "P9R1KI"),
        (
            "IKQ63G: since the reset, spawns time out for CWUEGJ",
            "P9R1KI",
        ),
        ("spawns time out for CIJMZQ since the reset", "P9R1KI"),
        ("IKQ63G, for WCJQSG. At 7am, one push had waited", "P9R1KI"),
        // Cadence's own address only takes answers.
        ("IKQ63G finding for CADENCE: the count", "P9R1KI"),
    ];
    for (text, owner) in cases {
        assert_eq!(
            owned(&finding(60, "IKQ63G", text)),
            owner,
            "{text:?} counted against the wrong owner"
        );
    }
    let owner_of = |from: &str, to: &[&str]| owned(&sent(60, from, "finding", to, "on the slots"));
    assert_eq!(
        owner_of("CIJMZQ", &["@IKQ63G", GROUP]),
        "IKQ63G",
        "a finding naming no owner wasn't counted against the address it went to"
    );
    assert_eq!(
        owner_of("IKQ63G", &["@IKQ63G", GROUP]),
        "P9R1KI",
        "a finding counted against its own sender"
    );
    assert_eq!(
        owner_of("CIJMZQ", &["@CADENCE", GROUP]),
        "P9R1KI",
        "a finding sent to cadence was counted against cadence"
    );
    assert_eq!(
        owner_of("CIJMZQ", &["@not one", GROUP]),
        "P9R1KI",
        "a finding counted against what isn't an address"
    );
}

#[test]
fn a_follow_up_adds_to_an_open_finding_and_its_landing_notes_are_its_check() {
    let first = finding(9_000, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    let more = answering(finding(8_900, "CIJMZQ", "CIJMZQ, two more cases"), &first);
    let talk = answer(8_800, "WCJQSG", "that's core #5928's, I think", &first);
    let caused = answer(8_700, "CIJMZQ", "this broke when core #5900 landed", &first);
    let landed = answer(8_600, "A2VLJN", "A2VLJN landed core #6000.", &more);
    let again = answer(
        8_500,
        "A2VLJN",
        "Landed core #6010 instead.\nIt replaces it.",
        &first,
    );
    let back = answering(finding(8_400, "CIJMZQ", "CIJMZQ: it's back"), &first);
    // On the first, it lands for the regression beneath it too, and adds
    // to the first's fix rather than replacing it.
    let part = answer(8_350, "A2VLJN", "Landed core #6020.", &first);
    let asked = answer(
        8_340,
        "CIJMZQ",
        "CIJMZQ: Landed core #6030? It still fails here.",
        &first,
    );
    let doubted = answer(8_330, "CIJMZQ", "Landed? Not that I saw.", &first);
    let note = sent(8_300, "WCJQSG", "fyi", &[GROUP], "rolled out harness 1.2");
    let on_note = answering(finding(8_200, "KP0L6A", "KP0L6A: 1.2 broke spawns"), &note);
    let elsewhere = sent(8_100, "IKQ63G", "finding", &["@WCJQSG"], "IKQ63G: not here");
    // After the note's thread holds a finding, a note there lands on it
    // alone, never on the first's.
    let late = answer(8_000, "KP0L6A", "Landed harness #1950.", &on_note);
    let posted = [
        first.clone(),
        more,
        talk,
        caused,
        landed,
        again,
        back.clone(),
        part,
        asked,
        doubted,
        note,
        on_note.clone(),
        elsewhere,
        late,
    ];
    let found = open_findings(&posted, "P9R1KI", &known());
    let ids: Vec<&str> = found.iter().map(|one| one.posted.id.as_str()).collect();
    assert_eq!(
        ids,
        [first.id.as_str(), back.id.as_str(), on_note.id.as_str()],
        "a follow-up to an open finding counted apart, one after its landing note or \
         answering an fyi was folded away, or one sent outside the group was read"
    );
    assert_eq!(
        found[0].landed,
        ["Landed core #6010 instead.", "Landed core #6020."],
        "a note saying instead didn't replace the notes before it, a later part didn't add \
         to them, or talk of a landing, or a question, was taken for one"
    );
    assert_eq!(
        found[0].landed_at,
        Some((NOW - 8_500) * 1000),
        "the fix wasn't dated from its earliest note still counted"
    );
    assert_eq!(
        found[1].landed,
        ["Landed core #6020."],
        "a note on the first finding didn't land for the regression beneath it"
    );
    assert_eq!(
        found[2].landed,
        ["Landed harness #1950."],
        "a landing note on a finding's thread didn't land for it"
    );
    assert!(
        !found[0].landed.iter().any(|line| line.contains("harness")),
        "a landing note in another thread landed here"
    );
    // A note answering a follow-up folded into its finding lands for it.
    let root = finding(500, "IKQ63G", "IKQ63G finding for A2VLJN: q");
    let folded = answering(finding(400, "CIJMZQ", "CIJMZQ: one more"), &root);
    let on_folded = answer(300, "A2VLJN", "Landed core #6040.", &folded);
    let found = open_findings(&[root, folded, on_folded], "P9R1KI", &known());
    assert_eq!(
        found[0].landed,
        ["Landed core #6040."],
        "a landing note on a folded follow-up didn't land for its finding"
    );
}

#[test]
fn a_follow_up_after_a_landing_note_waits_on_that_fix_and_counts_once_it_runs() {
    let first = finding(2 * DAY + 900, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    let landed = answer(2 * DAY + 800, "A2VLJN", "Landed core #6000.", &first);
    // Sent as a finding, a landing note still lands. Written before the
    // follow-up, it adds to the first's fix alone.
    let sent_as = answering(
        finding(2 * DAY + 750, "A2VLJN", "Landed core #6010 too."),
        &first,
    );
    let more = answering(
        finding(2 * DAY + 700, "CIJMZQ", "CIJMZQ: still seeing it"),
        &first,
    );
    let again = answering(
        finding(2 * DAY + 600, "CIJMZQ", "CIJMZQ: and again"),
        &first,
    );
    let found = open_findings(
        &[first, landed, sent_as, more.clone(), again],
        "P9R1KI",
        &known(),
    );
    let ids: Vec<&str> = found.iter().map(|one| one.posted.id.as_str()).collect();
    assert_eq!(
        ids[1..],
        [more.id.as_str()],
        "a second follow-up counted apart from the first, or a landing note sent as a \
         finding counted as one"
    );
    assert_eq!(
        (found[1].owner.as_str(), found[1].follows),
        ("A2VLJN", Some(0)),
        "a follow-up naming no owner wasn't owned as its thread's first, or didn't follow it"
    );
    assert_eq!(
        found[0].landed,
        ["Landed core #6000.", "Landed core #6010 too."],
        "a landing note sent as a finding didn't add to the fix"
    );
    let repos = Checkouts::from([("core".to_owned(), "/nowhere".into())]);
    let core = |number| Named {
        repo: "core".to_owned(),
        number,
    };
    let findings = findings_of(found, "P9R1KI");
    let merged = BTreeSet::from([core(6000), core(6010)]);
    let waiting = BTreeMap::from([(core(6010), "the last switch doesn't carry it")]);
    let none = BTreeSet::new();
    let judged = |unrun| Judged {
        merged: &merged,
        unread: &none,
        unrun,
        here: "here",
    };
    let waits = findings.measured(&repos, &judged(&waiting), NOW).behind;
    assert!(
        waits.len() == 1 && waits[0].contains(": x,"),
        "a follow-up counted while the fix it follows didn't run yet: {waits:?}"
    );
    let ran = findings
        .measured(&repos, &judged(&BTreeMap::new()), NOW)
        .behind;
    assert!(
        ran.len() == 1 && ran[0].contains("still seeing it"),
        "a follow-up didn't count once the fix it follows ran, or the fixed one did: {ran:?}"
    );
}

#[test]
fn a_landing_note_that_doubts_itself_or_was_cut_lands_nothing() {
    let first = finding(9_000, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    let doubts = answer(
        8_900,
        "CIJMZQ",
        "Landed core #6000 but it still fails here.",
        &first,
    );
    let cut = Posted {
        cut: true,
        ..answer(
            8_800,
            "A2VLJN",
            "Landed core #6001, core #6002 and core #60",
            &first,
        )
    };
    let landed = answer(8_700, "A2VLJN", "Landed core #6020.", &first);
    let kept = answer(
        8_600,
        "A2VLJN",
        "Landed core #6021 as well, not instead of #6020.",
        &first,
    );
    let found = open_findings(&[first, doubts, cut, landed, kept], "P9R1KI", &known());
    assert_eq!(
        found[0].landed,
        [
            "Landed core #6020.",
            "Landed core #6021 as well, not instead of #6020."
        ],
        "a note doubting itself or cut short landed, or one saying not instead replaced"
    );
    let mut long = format!("Landed {}", "core #6000, ".repeat(400));
    assert!(
        cut_to_opening(&mut long) && long.len() <= FIRST_LINE,
        "a first line past what's kept wasn't marked cut"
    );
    let mut whole = format!("Landed {}.\n{}", "core #6000, ".repeat(60), "x".repeat(900));
    let first_line = whole.lines().next().unwrap_or_default().to_owned();
    assert!(
        !cut_to_opening(&mut whole) && whole == first_line,
        "a first line past the opening but within what's kept was cut"
    );
}

#[test]
fn only_its_sender_withdraws_a_finding_and_only_by_saying_so() {
    let kept = finding(9_000, "IKQ63G", "IKQ63G: the other laptop is away");
    let refused = answer(
        8_900,
        "IKQ63G",
        "IKQ63G: not withdrawing, still away",
        &kept,
    );
    let doubted = answer(8_800, "CIJMZQ", "CIJMZQ: withdrawn? it's back", &kept);
    let asked = answer(8_750, "IKQ63G", "Withdrawn? No, still seeing it", &kept);
    let gone = finding(8_700, "IKQ63G", "IKQ63G: a slip");
    // Sent as a finding, as one was on 21 November.
    let withdrawn = answering(
        finding(8_600, "IKQ63G", "IKQ63G: withdrawn, it came back"),
        &gone,
    );
    let after = answering(finding(8_500, "CIJMZQ", "CIJMZQ: still seeing it"), &gone);
    let wrong = finding(8_400, "CIJMZQ", "CIJMZQ: wrong");
    let taken = Posted {
        supersedes: Some(wrong.id.clone()),
        ..sent(8_300, "A2VLJN", "fyi", &["@P9R1KI"], "ok")
    };
    let slip = finding(8_200, "CIJMZQ", "CIJMZQ: a slip of mine");
    let meant = Posted {
        supersedes: Some(slip.id.clone()),
        ..finding(8_100, "CIJMZQ", "CIJMZQ: what I meant")
    };
    let posted = [
        kept.clone(),
        refused,
        doubted,
        asked,
        gone,
        withdrawn,
        after.clone(),
        wrong.clone(),
        taken,
        slip,
        meant.clone(),
    ];
    let found = open_findings(&posted, "P9R1KI", &known());
    let ids: Vec<&str> = found.iter().map(|one| one.posted.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            kept.id.as_str(),
            after.id.as_str(),
            wrong.id.as_str(),
            meant.id.as_str()
        ],
        "a sender's refusal or question, or another's doubt, withdrew a finding, another's \
         supersedes took it away, or a withdrawal or the sender's own supersedes didn't"
    );
}

#[test]
fn its_owner_or_the_orchestrator_closes_a_finding_by_saying_none_is_needed() {
    let owned = finding(
        9_000,
        "IKQ63G",
        "IKQ63G finding for WCJQSG: the Mac can't reach",
    );
    let closed = answer(
        8_900,
        "WCJQSG",
        "WCJQSG: None: it reaches cells through the node since",
        &owned,
    );
    let unowned = finding(8_800, "CIJMZQ", "CIJMZQ: the host restarted for heap");
    // Sent as a finding, a None is still no finding of its own.
    let by_orchestrator = answering(
        finding(8_700, "P9R1KI", "P9R1KI: none: one night's event"),
        &unowned,
    );
    let strayed = finding(
        8_600,
        "IKQ63G",
        "IKQ63G finding for A2VLJN: pressure is back",
    );
    let stranger = answer(8_500, "CIJMZQ", "CIJMZQ: None: not mine to say", &strayed);
    let hedged = answer(8_450, "A2VLJN", "A2VLJN: None of the fixes held", &strayed);
    let asked = answer(8_400, "A2VLJN", "A2VLJN: None: is it gone?", &strayed);
    let posted = [
        owned,
        closed,
        unowned,
        by_orchestrator,
        strayed.clone(),
        stranger,
        hedged,
        asked,
    ];
    let found = open_findings(&posted, "P9R1KI", &known());
    let ids: Vec<&str> = found.iter().map(|one| one.posted.id.as_str()).collect();
    assert_eq!(
        ids,
        [strayed.id.as_str()],
        "its owner's or the orchestrator's None left a finding open, or a None counted as a \
         finding, or another's None, a None without its colon or one asking closed one"
    );
}

#[test]
fn a_none_closes_for_whom_its_finding_counts_against_or_the_orchestrator() {
    let owned = finding(9_000, "IKQ63G", "IKQ63G finding for A2VLJN: the slots");
    let by_orchestrator = answer(8_900, "P9R1KI", "P9R1KI: None: superseded", &owned);
    // A follow-up naming no owner counts against its thread's first's.
    let first = finding(8_800, "IKQ63G", "IKQ63G finding for OSPHT4: y");
    let fix = answer(8_700, "OSPHT4", "Landed core #6001.", &first);
    let back = answering(finding(8_600, "IKQ63G", "IKQ63G: y is back"), &first);
    let by_its_owner = answer(8_500, "OSPHT4", "OSPHT4: None: a one-off", &back);
    // Sent as a finding, answering one aged out, a None is still none.
    let aged = Posted {
        re: Some("1794000000000-IKQ63G-1-gone".to_owned()),
        ..finding(8_400, "WCJQSG", "WCJQSG: None: superseded")
    };
    let posted = [
        owned,
        by_orchestrator,
        first.clone(),
        fix,
        back,
        by_its_owner,
        aged,
    ];
    let ids: Vec<String> = open_findings(&posted, "P9R1KI", &known())
        .into_iter()
        .map(|one| one.posted.id)
        .collect();
    assert_eq!(
        ids,
        [first.id],
        "the orchestrator's None left an owned finding open, the owner a follow-up counts \
         against couldn't close it, or a None answering one aged out counted as a finding"
    );
}

#[test]
fn a_none_closes_what_was_said_beneath_it_before_and_not_after() {
    let first = finding(9_000, "IKQ63G", "IKQ63G finding for OSPHT4: the slots");
    let before = answering(finding(8_900, "CIJMZQ", "CIJMZQ: seen here too"), &first);
    let none = answer(8_800, "OSPHT4", "OSPHT4: None: a one-off", &first);
    let after = answering(finding(8_700, "CIJMZQ", "CIJMZQ: it's back"), &before);
    let posted = [first, before, none, after.clone()];
    let found = open_findings(&posted, "P9R1KI", &known());
    let open: Vec<(&str, &str)> = found
        .iter()
        .map(|one| (one.posted.id.as_str(), one.owner.as_str()))
        .collect();
    assert_eq!(
        open,
        [(after.id.as_str(), "OSPHT4")],
        "a None left a finding said beneath it before open, or one said after it closed, or \
         counted against another than the thread's owner"
    );
}

#[test]
fn a_none_on_a_follow_up_added_to_its_thread_closes_nothing_and_a_landing_under_one_is_none() {
    let first = finding(9_000, "IKQ63G", "IKQ63G finding for OSPHT4: the slots");
    let added = answering(finding(8_900, "CIJMZQ", "CIJMZQ: seen here too"), &first);
    let none = answer(8_800, "OSPHT4", "OSPHT4: None: a one-off", &added);
    let later = answering(finding(8_700, "CIJMZQ", "CIJMZQ: and again"), &added);
    let other = finding(8_600, "IKQ63G", "IKQ63G finding for OSPHT4: the pool");
    let ruled = answer(8_500, "OSPHT4", "OSPHT4: None: superseded", &other);
    let landing = finding(8_400, "CIJMZQ", "CIJMZQ: Landed core #6001.");
    let landing = answering(landing, &other);
    let posted = [first.clone(), added, none, later, other, ruled, landing];
    let found = open_findings(&posted, "P9R1KI", &known());
    let open: Vec<(&str, usize)> = found
        .iter()
        .map(|one| (one.posted.id.as_str(), one.root))
        .collect();
    assert_eq!(
        open,
        [(first.id.as_str(), 0)],
        "a None on a follow-up added to its thread cut the thread, or a landing note sent as \
         a finding beneath a closed one counted"
    );
}

#[test]
fn a_none_closes_only_with_a_reason_and_only_what_it_answers_or_names() {
    let a = finding(9_000, "IKQ63G", "IKQ63G finding for WCJQSG: a");
    let b = finding(8_990, "IKQ63G", "IKQ63G finding for WCJQSG: b");
    // By re to a, naming b first: a closes and b stays.
    let on_a = answer(
        8_900,
        "WCJQSG",
        &format!("WCJQSG: None: {} covers it", short_of(&b.id)),
        &a,
    );
    let bare = finding(8_800, "IKQ63G", "IKQ63G finding for WCJQSG: c");
    let unsaid = answer(8_700, "WCJQSG", "WCJQSG: None:", &bare);
    let gone = finding(8_600, "IKQ63G", "IKQ63G finding for WCJQSG: d");
    let no_why = sent(
        8_500,
        "WCJQSG",
        "fyi",
        &[GROUP],
        &format!("WCJQSG: None: {}", short_of(&gone.id)),
    );
    // An address is no reason, nor is a whole id, small letters and all,
    // nor an id's end all in letters.
    let addressed = format!("WCJQSG: None: {} WCJQSG", short_of(&gone.id));
    let addressed = sent(8_490, "WCJQSG", "fyi", &[GROUP], &addressed);
    let whole = finding(8_550, "ikq63g", "ikq63g finding for WCJQSG: f");
    let whole_bare = answer(
        8_450,
        "WCJQSG",
        &format!("WCJQSG: None: {}", whole.id),
        &whole,
    );
    let hexed = answer(8_440, "WCJQSG", "WCJQSG: None: deadbeef", &bare);
    // A None naming a finding said only after it names nothing.
    let early = sent(
        8_400,
        "WCJQSG",
        "fyi",
        &[GROUP],
        "WCJQSG: None: 8300, superseded",
    );
    let late = finding(8_300, "IKQ63G", "IKQ63G finding for WCJQSG: e");
    // Sent as a finding and tied to nothing, a None is still none.
    let loose = finding(8_200, "WCJQSG", "WCJQSG: None: ffff, superseded");
    let ids = open_once_kept(
        vec![
            a,
            b.clone(),
            on_a,
            bare.clone(),
            unsaid,
            gone.clone(),
            whole.clone(),
        ],
        vec![
            no_why,
            addressed,
            whole_bare,
            hexed,
            early,
            late.clone(),
            loose,
        ],
    );
    assert_eq!(
        ids,
        [b.id, bare.id, gone.id, whole.id, late.id],
        "a None closed what it named rather than what it answered, closed with no reason, \
         named a finding said after it, or a loose None counted as a finding"
    );
}

/// The ids of the findings open once `opened` is kept beside `kept`, now.
fn open_once_kept(kept: Vec<Posted>, opened: Vec<Posted>) -> Vec<String> {
    let posted = kept_beside(kept, opened, NOW * 1000, &known(), "P9R1KI");
    open_findings(&posted, "P9R1KI", &known())
        .into_iter()
        .map(|one| one.posted.id)
        .collect()
}

#[test]
fn a_none_names_a_finding_the_mesh_let_go_by_its_short_id() {
    // Kept here past the mesh's week, so nothing can answer them.
    let gone = finding(
        9 * DAY,
        "IKQ63G",
        "IKQ63G finding for WCJQSG: the Mac can't reach",
    );
    let other = finding(9 * DAY + 1, "IKQ63G", "IKQ63G finding for A2VLJN: pressure");
    let twin = finding(9 * DAY + 2, "IKQ63G", "IKQ63G finding for WCJQSG: a");
    let twin_too = finding(9 * DAY + 2, "CIJMZQ", "CIJMZQ finding for WCJQSG: b");
    let say = |ago: i64, from: &str, short: &str| {
        let text = format!("{from}: None: {short}, superseded");
        sent(ago, from, "fyi", &[GROUP], &text)
    };
    let opened = vec![
        say(60, "WCJQSG", &short_of(&gone.id)),
        say(50, "CIJMZQ", &short_of(&other.id)),
        say(40, "WCJQSG", &short_of(&twin.id)),
    ];
    // Named by its whole id, as its owner may copy it.
    let whole = finding(9 * DAY + 3, "IKQ63G", "IKQ63G finding for WCJQSG: c");
    let mut opened = opened;
    opened.push(say(30, "WCJQSG", &whole.id));
    // And by its short id in capitals, as a mesh id's hex may be copied.
    let mut capital = finding(9 * DAY + 4, "IKQ63G", "IKQ63G finding for WCJQSG: d");
    capital.id = format!("{}-ikq63g-1-ab12cd34", (NOW - 9 * DAY - 4) * 1000);
    opened.push(say(20, "WCJQSG", "AB12CD34"));
    let ids = open_once_kept(
        vec![
            gone,
            other.clone(),
            twin.clone(),
            twin_too.clone(),
            whole,
            capital,
        ],
        opened,
    );
    assert_eq!(
        ids,
        [twin_too.id, twin.id, other.id],
        "its owner's None naming a finding the mesh let go left it open, or another's None \
         closed one, or a name two findings share closed either"
    );
}

#[test]
fn a_none_sent_to_one_address_names_a_finding_as_one_sent_to_the_group_does() {
    // Kept here past the mesh's week, so nothing can answer them.
    let gone = finding(9 * DAY, "IKQ63G", "IKQ63G finding for A2VLJN: the Mac");
    let other = finding(9 * DAY + 1, "IKQ63G", "IKQ63G finding for A2VLJN: pressure");
    let unnamed = finding(9 * DAY + 2, "IKQ63G", "IKQ63G finding for A2VLJN: slots");
    // Opened this hour, after the None that names it is.
    let fresh = finding(120, "IKQ63G", "IKQ63G finding for A2VLJN: a host");
    let say = |ago: i64, from: &str, why: &str| {
        let text = format!("{from}: None: {why}");
        sent(ago, from, "fyi", &["CADENCE"], &text)
    };
    // The orchestrator's, to one address; another cell's, which closes
    // nothing; one naming no finding first; and its owner's.
    let opened = vec![
        say(60, "P9R1KI", &format!("{}, overtaken", short_of(&gone.id))),
        say(
            50,
            "CIJMZQ",
            &format!("{}, superseded", short_of(&other.id)),
        ),
        say(
            40,
            "P9R1KI",
            &format!("this one, {}", short_of(&unnamed.id)),
        ),
        say(30, "A2VLJN", &format!("{}, a one-off", short_of(&fresh.id))),
        fresh,
    ];
    let kept = vec![gone, other.clone(), unnamed.clone()];
    let open = |posted: &[Posted]| -> Vec<String> {
        open_findings(posted, "P9R1KI", &known())
            .into_iter()
            .map(|one| one.posted.id)
            .collect()
    };
    let posted = kept_beside(kept, opened.clone(), NOW * 1000, &known(), "P9R1KI");
    assert_eq!(
        open(&posted),
        [unnamed.id.clone(), other.id.clone()],
        "a None sent to one address by the orchestrator or the owner left the finding it \
         named open, or another cell's, or one naming no finding first, closed one"
    );
    assert!(
        !posted.iter().any(|one| one.text.contains("this one")),
        "a None sent to one address that names no finding was kept"
    );
    // The hour after opens the same files beside what it kept.
    let after = kept_beside(posted, opened, (NOW + 3600) * 1000, &known(), "P9R1KI");
    assert_eq!(
        open(&after),
        [unnamed.id, other.id],
        "a finding a None sent to one address closed was open again the hour after"
    );
}

#[test]
fn a_finding_closed_by_none_ages_out_as_a_landed_one_does() {
    let old = finding(30 * DAY, "IKQ63G", "IKQ63G finding for WCJQSG: x");
    let closed = answer(29 * DAY, "WCJQSG", "WCJQSG: None: superseded", &old);
    let open = finding(30 * DAY - 1, "IKQ63G", "IKQ63G finding for A2VLJN: y");
    let stranger = answer(29 * DAY, "CIJMZQ", "CIJMZQ: None: not mine", &open);
    // Owned by the orchestrator, as one naming no owner is.
    let unowned = finding(30 * DAY - 2, "IKQ63G", "IKQ63G: z");
    let ruled = answer(29 * DAY, "P9R1KI", "P9R1KI: None: superseded", &unowned);
    let posted = kept_beside(
        vec![old, closed, open.clone(), stranger.clone(), unowned, ruled],
        Vec::new(),
        NOW * 1000,
        &known(),
        "P9R1KI",
    );
    assert_eq!(
        posted,
        [open, stranger],
        "a finding closed by its owner's None was kept past four weeks, or one another's None \
         left open was let go"
    );
}

#[test]
fn a_thread_a_none_or_a_landing_note_closed_is_kept_whole_while_any_of_it_is() {
    let first = finding(KEPT_FOR + 300, "IKQ63G", "IKQ63G finding for OSPHT4: x");
    let beneath = answering(
        finding(KEPT_FOR - 300, "CIJMZQ", "CIJMZQ: seen here too"),
        &first,
    );
    let none = answer(KEPT_FOR - 400, "OSPHT4", "OSPHT4: None: a one-off", &first);
    let landed = finding(KEPT_FOR + 310, "IKQ63G", "IKQ63G finding for A2VLJN: y");
    let added = answering(
        finding(KEPT_FOR - 310, "CIJMZQ", "CIJMZQ: here too"),
        &landed,
    );
    let fix = answer(KEPT_FOR - 410, "A2VLJN", "Landed core #6001.", &landed);
    let ids = open_once_kept(
        vec![first, beneath, none, landed.clone(), added, fix],
        Vec::new(),
    );
    assert_eq!(
        ids,
        [landed.id],
        "a closed finding aged out from under what was said beneath it, which then counted \
         on its own"
    );
}

#[test]
fn a_landing_note_on_a_finding_a_none_closed_reaches_a_regression_beneath_it() {
    let first = finding(9_000, "IKQ63G", "IKQ63G finding for OSPHT4: the slots");
    let none = answer(8_900, "OSPHT4", "OSPHT4: None: a one-off", &first);
    let back = answering(finding(8_800, "CIJMZQ", "CIJMZQ: it's back"), &first);
    let fix = answer(8_700, "OSPHT4", "Landed core #6001.", &first);
    let again = answering(finding(8_600, "CIJMZQ", "CIJMZQ: and again"), &first);
    let found = open_findings(
        &[first, none, back.clone(), fix, again.clone()],
        "P9R1KI",
        &known(),
    );
    let open: Vec<(&str, usize, Option<usize>, usize)> = found
        .iter()
        .map(|one| {
            (
                one.posted.id.as_str(),
                one.landed.len(),
                one.follows,
                one.root,
            )
        })
        .collect();
    assert_eq!(
        open,
        [
            (back.id.as_str(), 1, None, 0),
            (again.id.as_str(), 0, Some(0), 0)
        ],
        "a landing note on a finding a None closed missed the regression said beneath it, or \
         one said after that fix counted apart from its thread"
    );
}

#[test]
fn a_past_orchestrators_none_closes_only_what_it_said_while_it_held_the_role() {
    let then = finding(9_000, "IKQ63G", "IKQ63G: the relay drops a turn");
    let said_then = answer(200, "P9R1KI", "P9R1KI: None: superseded", &then);
    let since = finding(8_000, "IKQ63G", "IKQ63G: the pool");
    let said_since = answer(50, "P9R1KI", "P9R1KI: None: superseded", &since);
    let now = finding(7_000, "IKQ63G", "IKQ63G: the slots");
    let said_now = answer(40, "KP0L6A", "KP0L6A: None: superseded", &now);
    let orchestrators = Orchestrators {
        now: "KP0L6A".to_owned(),
        past: [("P9R1KI".to_owned(), (NOW - 100) * 1000)].into(),
        ..Orchestrators::default()
    };
    let posted = [then, said_then, since.clone(), said_since, now, said_now];
    let open: Vec<(String, String)> = super::open_findings(&posted, &orchestrators, &known())
        .into_iter()
        .map(|one| (one.posted.id, one.owner))
        .collect();
    assert_eq!(
        open,
        [(since.id, "KP0L6A".to_owned())],
        "a past orchestrator's None said while it held the role left its finding open, one \
         it said after closed one, or the orchestrator now couldn't close one"
    );
}

#[test]
fn a_look_counts_and_closes_as_the_orchestrator_the_hour_last_ran_under() {
    let account = tempfile::tempdir().expect("a scratch folder");
    let messages = account.path().join("messages");
    let kept = account.path().join("symbiosis.json");
    let ruled = finding(9_000, "IKQ63G", "IKQ63G: the relay drops a turn");
    let open = finding(8_000, "IKQ63G", "IKQ63G: the pool");
    let none = answer(7_000, "P9R1KI", "P9R1KI: None: superseded", &ruled);
    for (one, ago) in [(&ruled, 9_000), (&open, 8_000), (&none, 7_000)] {
        put(&messages, one, ago);
    }
    read_at(&messages, &kept, true);
    let look = read(&messages, NOW, &kept, None).expect("a look");
    let found: Vec<(String, String)> =
        super::open_findings(&look.posted, &look.orchestrators, &look.known)
            .into_iter()
            .map(|one| (one.posted.id, one.owner))
            .collect();
    assert_eq!(
        (look.orchestrators.now.as_str(), found),
        ("P9R1KI", vec![(open.id, "P9R1KI".to_owned())]),
        "a look counted a finding naming no owner against another than the orchestrator the \
         hour last ran under, or left one it closed open"
    );
}

#[test]
fn an_orchestrator_past_what_is_kept_is_forgotten() {
    let account = tempfile::tempdir().expect("a scratch folder");
    let messages = account.path().join("messages");
    let kept = account.path().join("symbiosis.json");
    std::fs::create_dir_all(&messages).expect("a mesh");
    let old = Kept {
        v: VERSION,
        orchestrators: [
            ("OLD001".to_owned(), (NOW - KEPT_FOR - 100) * 1000),
            ("OLD002".to_owned(), (NOW - KEPT_FOR + 100) * 1000),
        ]
        .into(),
        ..Kept::default()
    };
    std::fs::write(&kept, serde_json::to_string(&old).expect("json")).expect("kept");
    let look = read(&messages, NOW, &kept, None).expect("a look");
    let past: Vec<&str> = look.orchestrators.past.keys().map(String::as_str).collect();
    assert_eq!(
        (look.orchestrators.now.as_str(), past),
        ("OLD002", vec!["OLD002"]),
        "an orchestrator last seen before anything kept was remembered, or one since forgotten"
    );
}

#[test]
fn a_none_said_before_the_role_moved_closes_after_the_outgoing_orchestrators_last_hour() {
    let account = tempfile::tempdir().expect("a scratch folder");
    let messages = account.path().join("messages");
    let kept = account.path().join("symbiosis.json");
    std::fs::create_dir_all(&messages).expect("a mesh");
    let first = finding(5_400, "IKQ63G", "IKQ63G: the relay drops a turn");
    // Said after its last hour, before the next ran under another.
    let none = answer(1_800, "OUT001", "OUT001: None: superseded", &first);
    let old = Kept {
        v: VERSION,
        posted: vec![first, none],
        orchestrators: [("OUT001".to_owned(), (NOW - 3_600) * 1000)].into(),
        ..Kept::default()
    };
    std::fs::write(&kept, serde_json::to_string(&old).expect("json")).expect("kept");
    let hour = read(&messages, NOW, &kept, Some("IN0001")).expect("a reading");
    let found = super::open_findings(&hour.posted, &hour.orchestrators, &hour.known);
    assert_eq!(
        (found.len(), hour.orchestrators.past.get("OUT001").copied()),
        (0, Some(NOW * 1000 - 1)),
        "a None the outgoing orchestrator said before the handoff closed nothing"
    );
}

#[test]
fn the_outgoing_orchestrator_holds_the_role_only_until_the_handoff() {
    let account = tempfile::tempdir().expect("a scratch folder");
    let messages = account.path().join("messages");
    let kept = account.path().join("symbiosis.json");
    std::fs::create_dir_all(&messages).expect("a mesh");
    // OUT001 sorts after IN0001, so a tie between them is broken its way.
    let old = Kept {
        v: VERSION,
        orchestrators: [("OUT001".to_owned(), (NOW - 7_200) * 1000)].into(),
        ..Kept::default()
    };
    std::fs::write(&kept, serde_json::to_string(&old).expect("json")).expect("kept");
    let first = finding(5_400, "IKQ63G", "IKQ63G: the relay drops a turn");
    put(&messages, &first, 5_400);
    let handoff = read(&messages, NOW - 3_600, &kept, Some("IN0001")).expect("the handoff");
    // Looked at by hand before the next hour, the two must not tie.
    let between = read(&messages, NOW - 3_000, &kept, None).expect("a look");
    // Said once the role had moved, it closes nothing.
    let late = answer(1_800, "OUT001", "OUT001: None: superseded", &first);
    put(&messages, &late, 1_800);
    let hour = read(&messages, NOW, &kept, Some("IN0001")).expect("the hour after");
    let found = super::open_findings(&hour.posted, &hour.orchestrators, &hour.known);
    let look = read(&messages, NOW, &kept, None).expect("a look");
    assert_eq!(
        (
            handoff.orchestrators.now.as_str(),
            between.orchestrators.now.as_str(),
            found.len(),
            hour.orchestrators.past.get("OUT001").copied(),
            look.orchestrators.now.as_str()
        ),
        (
            "IN0001",
            "IN0001",
            1,
            Some((NOW - 3_600) * 1000 - 1),
            "IN0001"
        ),
        "the outgoing orchestrator kept the role past the handoff, so a None it said after \
         closed its finding"
    );
}

/// A scratch account whose store, in a folder of its own so a test can
/// shut it, keeps each of `orchestrators` by its last hour, in seconds
/// before `NOW`: the account, its messages, the store's folder and its
/// kept file.
fn kept_in_a_store(
    orchestrators: &[(&str, i64)],
) -> (
    tempfile::TempDir,
    std::path::PathBuf,
    std::path::PathBuf,
    std::path::PathBuf,
) {
    let account = tempfile::tempdir().expect("a scratch folder");
    let messages = account.path().join("messages");
    let store = account.path().join("store");
    let kept = store.join("symbiosis.json");
    std::fs::create_dir_all(&messages).expect("a mesh");
    std::fs::create_dir_all(&store).expect("a store");
    let old = Kept {
        v: VERSION,
        orchestrators: orchestrators
            .iter()
            .map(|&(address, ago)| (address.to_owned(), (NOW - ago) * 1000))
            .collect(),
        ..Kept::default()
    };
    std::fs::write(&kept, serde_json::to_string(&old).expect("json")).expect("kept");
    (account, messages, store, kept)
}

#[test]
fn a_handoff_kept_by_no_hour_still_ends_the_outgoing_orchestrators_role_an_hour_on() {
    let (_account, messages, store, kept) = kept_in_a_store(&[("OUT002", 7_200)]);
    let first = finding(5_400, "IKQ63G", "IKQ63G: the relay drops a turn");
    put(&messages, &first, 5_400);
    // The hour that saw IN0002 take the role can't keep it, so the hour
    // after reads the store from before the handoff.
    std::fs::set_permissions(&store, std::fs::Permissions::from_mode(0o555)).expect("shut");
    let handoff = read(&messages, NOW - 3_600, &kept, Some("IN0002")).expect("the handoff");
    std::fs::set_permissions(&store, std::fs::Permissions::from_mode(0o755)).expect("open");
    // Said once the role had moved, it closes nothing.
    let late = answer(1_800, "OUT002", "OUT002: None: superseded", &first);
    put(&messages, &late, 1_800);
    let hour = read(&messages, NOW, &kept, Some("IN0002")).expect("the hour after");
    let found = super::open_findings(&hour.posted, &hour.orchestrators, &hour.known);
    assert_eq!(
        (
            handoff.unkept.is_some(),
            found.len(),
            hour.orchestrators.past.get("OUT002").copied()
        ),
        (true, 1, Some((NOW - 7_200) * 1000 + NEXT_HOUR_MS)),
        "a keep failing at the handoff let the outgoing orchestrator hold the role until the \
         hour after, so a None it said between closed its finding"
    );
}

#[test]
fn a_none_said_after_an_unkept_hour_the_outgoing_orchestrator_ran_stays_open() {
    let (_account, messages, store, kept) = kept_in_a_store(&[("OUT003", 7_200)]);
    let first = finding(5_400, "IKQ63G", "IKQ63G: the relay drops a turn");
    put(&messages, &first, 5_400);
    // OUT003 still holds the role, but its hour can't keep that, so the
    // store reads as if the role had moved then.
    std::fs::set_permissions(&store, std::fs::Permissions::from_mode(0o555)).expect("shut");
    let unkept = read(&messages, NOW - 3_600, &kept, Some("OUT003")).expect("its hour");
    std::fs::set_permissions(&store, std::fs::Permissions::from_mode(0o755)).expect("open");
    let none = answer(1_800, "OUT003", "OUT003: None: superseded", &first);
    put(&messages, &none, 1_800);
    let hour = read(&messages, NOW, &kept, Some("IN0003")).expect("the handoff");
    let found = super::open_findings(&hour.posted, &hour.orchestrators, &hour.known);
    // Its None waits to be said again, rather than a None said once the
    // role had moved closing in its place; the card says which it may be.
    assert_eq!(
        (
            unkept
                .unkept
                .is_some_and(|why| why.contains("closes nothing")),
            found.len(),
            hour.orchestrators.past.get("OUT003").copied()
        ),
        (true, 1, Some((NOW - 7_200) * 1000 + NEXT_HOUR_MS)),
        "an unkept hour's handoff took the outgoing orchestrator to hold the role until it, \
         or the card didn't say its None may close nothing"
    );
}

#[test]
fn a_none_the_incoming_orchestrator_said_before_an_unkept_hour_stays_open() {
    let (_account, messages, store, kept) = kept_in_a_store(&[("OUT004", 7_200)]);
    let first = finding(5_400, "IKQ63G", "IKQ63G: the relay drops a turn");
    put(&messages, &first, 5_400);
    // OUT004 still holds the role, but its hour can't keep that.
    std::fs::set_permissions(&store, std::fs::Permissions::from_mode(0o555)).expect("shut");
    read(&messages, NOW - 3_600, &kept, Some("OUT004")).expect("its hour");
    std::fs::set_permissions(&store, std::fs::Permissions::from_mode(0o755)).expect("open");
    // Said by IN0004 while OUT004 still held the role, before that hour.
    let early = answer(4_500, "IN0004", "IN0004: None: superseded", &first);
    put(&messages, &early, 4_500);
    let hour = read(&messages, NOW, &kept, Some("IN0004")).expect("the handoff");
    let found = super::open_findings(&hour.posted, &hour.orchestrators, &hour.known);
    assert_eq!(
        (found.len(), hour.orchestrators.from.get("IN0004").copied()),
        (1, Some(NOW * 1000 - NEXT_HOUR_MS)),
        "after an unkept hour the incoming orchestrator was taken to hold the role from the \
         last kept one, so a None it said before it held the role closed its finding"
    );
}

#[test]
fn a_none_a_returning_orchestrator_said_before_an_unkept_hour_stays_open() {
    let (_account, messages, store, kept) =
        kept_in_a_store(&[("BACK05", 10_800), ("OUT005", 7_200)]);
    let first = finding(5_400, "IKQ63G", "IKQ63G: the relay drops a turn");
    put(&messages, &first, 5_400);
    // OUT005 still holds the role, but its hour can't keep that.
    std::fs::set_permissions(&store, std::fs::Permissions::from_mode(0o555)).expect("shut");
    read(&messages, NOW - 3_600, &kept, Some("OUT005")).expect("its hour");
    std::fs::set_permissions(&store, std::fs::Permissions::from_mode(0o755)).expect("open");
    // Said by BACK05 while still away, before that hour.
    let early = answer(4_500, "BACK05", "BACK05: None: superseded", &first);
    put(&messages, &early, 4_500);
    let hour = read(&messages, NOW, &kept, Some("BACK05")).expect("the return");
    let found = super::open_findings(&hour.posted, &hour.orchestrators, &hour.known);
    assert_eq!(
        (found.len(), hour.orchestrators.away.get("BACK05").cloned()),
        (
            1,
            Some(vec![((NOW - 10_800) * 1000, NOW * 1000 - NEXT_HOUR_MS)])
        ),
        "after an unkept hour a returning orchestrator's time away ended at the last kept \
         hour, so a None it said while still away closed its finding"
    );
}

#[test]
fn a_none_said_before_its_sender_held_the_role_closes_nothing() {
    let account = tempfile::tempdir().expect("a scratch folder");
    let messages = account.path().join("messages");
    let kept = account.path().join("symbiosis.json");
    std::fs::create_dir_all(&messages).expect("a mesh");
    let old = Kept {
        v: VERSION,
        orchestrators: [("OUT001".to_owned(), (NOW - 7_200) * 1000)].into(),
        ..Kept::default()
    };
    std::fs::write(&kept, serde_json::to_string(&old).expect("json")).expect("kept");
    // Each names its owner, so the orchestrator closes it only as that.
    let early = finding(9_000, "IKQ63G", "IKQ63G for A2VLJN: the relay drops a turn");
    put(&messages, &early, 9_000);
    // Said while OUT001 still held the role, before IN0001 took it.
    let before = answer(8_000, "IN0001", "IN0001: None: superseded", &early);
    put(&messages, &before, 8_000);
    // Naming none, it counts against IN0001 once IN0001 holds the role,
    // which closes it only as the orchestrator, from when it took the role.
    let unowned = finding(8_500, "IKQ63G", "IKQ63G: the cache is cold");
    put(&messages, &unowned, 8_500);
    let early_none = answer(8_200, "IN0001", "IN0001: None: warmed", &unowned);
    put(&messages, &early_none, 8_200);
    // Naming IN0001, it is IN0001's own, which its owner closes at any time.
    let its_own = finding(8_400, "A2VLJN", "A2VLJN for IN0001: the drive fills");
    put(&messages, &its_own, 8_400);
    let owners_none = answer(8_300, "IN0001", "IN0001: None: rotated", &its_own);
    put(&messages, &owners_none, 8_300);
    let gap = finding(6_000, "A2VLJN", "A2VLJN for IKQ63G: the lock drifts");
    put(&messages, &gap, 6_000);
    // Said after OUT001's last hour, as the role moved, it still closes.
    let moving = answer(5_000, "IN0001", "IN0001: None: the lock is pinned", &gap);
    put(&messages, &moving, 5_000);
    read(&messages, NOW - 3_600, &kept, Some("IN0001")).expect("the handoff");
    let hour = read(&messages, NOW, &kept, Some("IN0001")).expect("the hour after");
    let found = super::open_findings(&hour.posted, &hour.orchestrators, &hour.known);
    let open: Vec<&str> = found.iter().map(|one| one.posted.id.as_str()).collect();
    assert_eq!(
        open,
        [early.id.as_str(), unowned.id.as_str()],
        "a None said before its sender held the role closed a finding, owned or not, or one \
         said as it took the role or by the finding's own owner didn't"
    );
}

#[test]
fn an_orchestrator_back_in_the_role_closes_nothing_by_what_it_said_while_another_held_it() {
    let account = tempfile::tempdir().expect("a scratch folder");
    let messages = account.path().join("messages");
    let kept = account.path().join("symbiosis.json");
    std::fs::create_dir_all(&messages).expect("a mesh");
    // BACK01 held the role, then MID001 from BACK01's last hour to its own.
    let old = Kept {
        v: VERSION,
        orchestrators: [
            ("BACK01".to_owned(), (NOW - 9_000) * 1000),
            ("MID001".to_owned(), (NOW - 7_200) * 1000),
        ]
        .into(),
        orchestrators_from: [
            ("BACK01".to_owned(), (NOW - 12_000) * 1000),
            ("MID001".to_owned(), (NOW - 9_000) * 1000),
        ]
        .into(),
        ..Kept::default()
    };
    std::fs::write(&kept, serde_json::to_string(&old).expect("json")).expect("kept");
    let early = finding(12_800, "IKQ63G", "IKQ63G: the pool drains");
    let before_first = answer(12_500, "BACK01", "BACK01: None: refilled", &early);
    let first = finding(9_800, "IKQ63G", "IKQ63G: the relay drops a turn");
    let in_first = answer(9_500, "BACK01", "BACK01: None: superseded", &first);
    let between = finding(8_500, "IKQ63G", "IKQ63G: the cache is cold");
    let in_gap = answer(8_000, "BACK01", "BACK01: None: warmed", &between);
    let back = finding(6_000, "IKQ63G", "IKQ63G: the lock drifts");
    let on_return = answer(5_000, "BACK01", "BACK01: None: pinned", &back);
    for one in [
        &early,
        &before_first,
        &first,
        &in_first,
        &between,
        &in_gap,
        &back,
        &on_return,
    ] {
        put(&messages, one, NOW - one.written / 1000);
    }
    read(&messages, NOW - 3_600, &kept, Some("BACK01")).expect("the return");
    let hour = read(&messages, NOW, &kept, Some("BACK01")).expect("the hour after");
    let found = super::open_findings(&hour.posted, &hour.orchestrators, &hour.known);
    let open: Vec<&str> = found.iter().map(|one| one.posted.id.as_str()).collect();
    assert_eq!(
        open,
        [early.id.as_str(), between.id.as_str()],
        "an orchestrator back in the role closed a finding by a None said while another held \
         it, or before it first took it, or one said in either of its own times didn't close"
    );
    // Its first start stays as it was, so a reading that knows nothing of
    // its time away is only as lenient as before, reopening nothing.
    let stored: Kept =
        serde_json::from_str(&std::fs::read_to_string(&kept).expect("kept")).expect("json");
    assert_eq!(
        stored.orchestrators_from.get("BACK01").copied(),
        Some((NOW - 12_000) * 1000),
        "a return moved when its orchestrator first took the role"
    );
}

#[test]
fn a_time_away_from_the_role_is_kept_with_nothing_said_in_it() {
    let account = tempfile::tempdir().expect("a scratch folder");
    let messages = account.path().join("messages");
    let kept = account.path().join("symbiosis.json");
    std::fs::create_dir_all(&messages).expect("a mesh");
    let old = Kept {
        v: VERSION,
        orchestrators: [
            ("QUIET1".to_owned(), (NOW - 9_000) * 1000),
            ("MID002".to_owned(), (NOW - 7_200) * 1000),
        ]
        .into(),
        ..Kept::default()
    };
    std::fs::write(&kept, serde_json::to_string(&old).expect("json")).expect("kept");
    read(&messages, NOW - 3_600, &kept, Some("QUIET1")).expect("the return");
    read(&messages, NOW, &kept, Some("QUIET1")).expect("the hour after");
    let stored: Kept =
        serde_json::from_str(&std::fs::read_to_string(&kept).expect("kept")).expect("json");
    assert_eq!(
        stored.orchestrators_away.get("QUIET1"),
        Some(&vec![((NOW - 9_000) * 1000, (NOW - 7_200) * 1000)]),
        "a time away was forgotten for want of anything said in it, so a None read in it later \
         would close"
    );
}

#[test]
fn a_time_away_past_what_is_kept_stays_while_a_none_said_in_it_is_kept() {
    let account = tempfile::tempdir().expect("a scratch folder");
    let messages = account.path().join("messages");
    let kept = account.path().join("symbiosis.json");
    std::fs::create_dir_all(&messages).expect("a mesh");
    // AWAY01 held the role, then MID003, both ended past what is kept; a
    // finding naming none, and AWAY01's None on it while MID003 held it,
    // are kept as a thread still open.
    let stuck = finding(38 * DAY, "IKQ63G", "IKQ63G: the drain is stuck");
    let unstuck = answer(35 * DAY, "AWAY01", "AWAY01: None: unstuck", &stuck);
    let old = Kept {
        v: VERSION,
        posted: vec![stuck.clone(), unstuck],
        known: known(),
        orchestrators: [
            ("AWAY01".to_owned(), (NOW - 40 * DAY) * 1000),
            ("MID003".to_owned(), (NOW - 30 * DAY) * 1000),
        ]
        .into(),
        ..Kept::default()
    };
    std::fs::write(&kept, serde_json::to_string(&old).expect("json")).expect("kept");
    // AWAY01 came back an hour after MID003's last hour, past what is kept.
    read(&messages, NOW - 30 * DAY + 3_600, &kept, Some("AWAY01")).expect("the return");
    let hour = read(&messages, NOW, &kept, Some("AWAY01")).expect("the hour after");
    let found = super::open_findings(&hour.posted, &hour.orchestrators, &hour.known);
    let open: Vec<&str> = found.iter().map(|one| one.posted.id.as_str()).collect();
    assert_eq!(
        open,
        [stuck.id.as_str()],
        "a time away past what is kept was forgotten while a None said in it was kept, so the \
         None closed its finding"
    );
    let stored: Kept =
        serde_json::from_str(&std::fs::read_to_string(&kept).expect("kept")).expect("json");
    assert_eq!(
        stored.orchestrators_away.get("AWAY01"),
        Some(&vec![((NOW - 40 * DAY) * 1000, (NOW - 30 * DAY) * 1000)]),
        "a time away was forgotten while a None said in it was kept"
    );
}

#[test]
fn one_naming_no_owner_beneath_a_finding_the_role_closed_waits_for_the_role() {
    let account = tempfile::tempdir().expect("a scratch folder");
    let messages = account.path().join("messages");
    let kept = account.path().join("symbiosis.json");
    std::fs::create_dir_all(&messages).expect("a mesh");
    let old = Kept {
        v: VERSION,
        orchestrators: [("OUT001".to_owned(), (NOW - 7_200) * 1000)].into(),
        ..Kept::default()
    };
    std::fs::write(&kept, serde_json::to_string(&old).expect("json")).expect("kept");
    // Naming none, closed by OUT001 while it held the role.
    let stalls = finding(9_500, "IKQ63G", "IKQ63G: the queue stalls");
    put(&messages, &stalls, 9_500);
    let drained = answer(7_600, "OUT001", "OUT001: None: drained", &stalls);
    put(&messages, &drained, 7_600);
    // Beneath it, naming none, and closed by IN0001 before it took the role.
    let again = answering(
        finding(7_400, "IKQ63G", "IKQ63G: the queue stalls again"),
        &stalls,
    );
    put(&messages, &again, 7_400);
    let early = answer(7_300, "IN0001", "IN0001: None: drained again", &again);
    put(&messages, &early, 7_300);
    // Naming its owner, closed by it, and beneath it one naming none, which
    // its parent's owner closes at any time.
    let disk = finding(9_400, "IKQ63G", "IKQ63G for A2VLJN: the disk fills");
    put(&messages, &disk, 9_400);
    let cleared = answer(7_700, "A2VLJN", "A2VLJN: None: cleared", &disk);
    put(&messages, &cleared, 7_700);
    let refills = answering(finding(7_500, "IKQ63G", "IKQ63G: it fills again"), &disk);
    put(&messages, &refills, 7_500);
    let owners = answer(7_350, "A2VLJN", "A2VLJN: None: cleared again", &refills);
    put(&messages, &owners, 7_350);
    // Beneath another the role closed, one naming none, which IN0001
    // closes once it holds the role.
    let slow = finding(9_300, "IKQ63G", "IKQ63G: the hour runs slow");
    put(&messages, &slow, 9_300);
    let sped = answer(7_650, "OUT001", "OUT001: None: sped", &slow);
    put(&messages, &sped, 7_650);
    let slower = answering(finding(7_450, "IKQ63G", "IKQ63G: slower still"), &slow);
    put(&messages, &slower, 7_450);
    let held = answer(5_000, "IN0001", "IN0001: None: sped again", &slower);
    put(&messages, &held, 5_000);
    read(&messages, NOW - 3_600, &kept, Some("IN0001")).expect("the handoff");
    let hour = read(&messages, NOW, &kept, Some("IN0001")).expect("the hour after");
    let found = super::open_findings(&hour.posted, &hour.orchestrators, &hour.known);
    let open: Vec<&str> = found.iter().map(|one| one.posted.id.as_str()).collect();
    assert_eq!(
        open,
        [again.id.as_str()],
        "one naming no owner beneath a finding the role closed was closed by a None said \
         before its sender held the role, or the one above it reopened, or one beneath a \
         finding its owner closed didn't close by that owner, or the role, once held, couldn't \
         close one"
    );
}

#[test]
fn an_orchestrator_tied_for_the_latest_takes_no_handoff() {
    let account = tempfile::tempdir().expect("a scratch folder");
    let messages = account.path().join("messages");
    let kept = account.path().join("symbiosis.json");
    std::fs::create_dir_all(&messages).expect("a mesh");
    let old = Kept {
        v: VERSION,
        orchestrators: [
            ("IN0001".to_owned(), (NOW - 3_600) * 1000),
            ("OUT001".to_owned(), (NOW - 3_600) * 1000),
        ]
        .into(),
        ..Kept::default()
    };
    std::fs::write(&kept, serde_json::to_string(&old).expect("json")).expect("kept");
    let hour = read(&messages, NOW, &kept, Some("IN0001")).expect("a reading");
    assert_eq!(
        hour.orchestrators.past.get("OUT001").copied(),
        Some((NOW - 3_600) * 1000),
        "an orchestrator tied with the one holding the role was handed it again"
    );
}

#[test]
fn an_orchestrator_is_remembered_while_a_none_it_said_is_kept() {
    let account = tempfile::tempdir().expect("a scratch folder");
    let messages = account.path().join("messages");
    let kept = account.path().join("symbiosis.json");
    std::fs::create_dir_all(&messages).expect("a mesh");
    let first = finding(KEPT_FOR + 600, "IKQ63G", "IKQ63G: the relay drops a turn");
    let none = answer(KEPT_FOR + 500, "OLD003", "OLD003: None: superseded", &first);
    // Said since, it keeps the whole thread, the None with it.
    let seen = answer(100, "CIJMZQ", "CIJMZQ: seen, thanks", &first);
    let old = Kept {
        v: VERSION,
        posted: vec![first, none, seen],
        // P9R1KI holds the role already, so no handoff stamps OLD003 anew:
        // only the thread keeps it.
        orchestrators: [
            ("OLD003".to_owned(), (NOW - KEPT_FOR - 400) * 1000),
            ("P9R1KI".to_owned(), (NOW - 3_600) * 1000),
        ]
        .into(),
        ..Kept::default()
    };
    std::fs::write(&kept, serde_json::to_string(&old).expect("json")).expect("kept");
    let hour = read_at(&messages, &kept, true);
    let found = super::open_findings(&hour.posted, &hour.orchestrators, &hour.known);
    let again = read_at(&messages, &kept, true);
    let past: Vec<&str> = again
        .orchestrators
        .past
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        (hour.posted.len(), found.len(), past),
        (3, 0, vec!["OLD003", "P9R1KI"]),
        "a past orchestrator was forgotten while a None it said was kept, opening its finding \
         again"
    );
}

/// Writes `one` into `folder`, as the file it names, written `ago` seconds
/// before `NOW`.
fn put(folder: &Path, one: &Posted, ago: i64) {
    put_as(
        folder,
        &format!("{}.json", one.id),
        &serde_json::to_string(one).expect("json"),
        ago,
    );
}

/// Writes `text` into `folder` as `name`, written `ago` seconds before `NOW`.
fn put_as(folder: &Path, name: &str, text: &str, ago: i64) {
    std::fs::create_dir_all(folder).expect("a folder");
    let file = folder.join(name);
    std::fs::write(&file, text).expect("written");
    let at = UNIX_EPOCH + Duration::from_secs(u64::try_from(NOW - ago).expect("after 1970"));
    std::fs::File::options()
        .write(true)
        .open(&file)
        .and_then(|open| open.set_modified(at))
        .expect("its time set");
}

/// What a reading of `messages` at `NOW` kept at `kept` holds.
fn read_at(messages: &Path, kept: &Path, keeps: bool) -> Read {
    read(messages, NOW, kept, keeps.then_some("P9R1KI")).expect("a reading")
}

#[test]
fn a_reading_opens_only_what_this_machine_wrote_since_the_last() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let messages = root.path().join("messages");
    let first = finding(3_600, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    put(&messages, &first, 3_600);
    put(
        &messages,
        &sent(3_000, "WCJQSG", "fyi", &["@16V6F4"], "elsewhere"),
        3_000,
    );
    let forged = Posted {
        from: "CIJMZQ".to_owned(),
        ..finding(2_950, "IKQ63G", "IKQ63G: in another's name")
    };
    put(&messages, &forged, 2_950);
    put_as(
        &messages,
        "1795259000000-IKQ63G-1-x.json",
        &serde_json::to_string(&first).expect("json"),
        2_900,
    );
    let kept = root.path().join("symbiosis.json");
    // A reading of another shape, however far it says it got, is read anew.
    std::fs::write(
        &kept,
        r#"{"v":0,"through_ms":99999999999999,"posted":[],"known":[]}"#,
    )
    .expect("an old reading");
    assert_eq!(
        read_at(&messages, &kept, false).posted,
        std::slice::from_ref(&first),
        "the group's message wasn't read, an old reading's mark was followed, or another \
         message, a forged one or one copied under another name was"
    );
    assert!(
        std::fs::read_to_string(&kept).is_ok_and(|text| text.contains("\"v\":0")),
        "a look by hand kept its reading"
    );
    assert_eq!(
        read_at(&messages, &kept, true).posted,
        std::slice::from_ref(&first)
    );
    // Written before the last reading's mark, a file isn't opened again,
    // however it's named; written since, it is, even named days back and
    // filed in an old day's folder, as one relayed late would be, or
    // stamped hours ahead by a fast clock. Each is aged and ordered by
    // when it was written here, never by its sender's stamp.
    put(
        &messages,
        &finding(7_200, "IKQ63G", "IKQ63G: written long ago"),
        7_200,
    );
    let late = finding(3 * DAY, "CIJMZQ", "CIJMZQ: relayed late");
    put(&messages.join("2026-11-18"), &late, 60);
    let landed = answer(30, "A2VLJN", "A2VLJN landed core #6000.", &first);
    put(&messages, &landed, 30);
    let ahead = finding(-2 * 3_600, "IKQ63G", "IKQ63G: from a clock two hours fast");
    put(&messages, &ahead, 20);
    assert_eq!(
        read_at(&messages, &kept, true).posted,
        [first, written(&late, 60), landed, written(&ahead, 20)],
        "the next reading opened files from before the last, missed one written since, \
         ordered them by their senders' clocks, or lost what it kept"
    );
}

#[test]
fn a_file_written_just_behind_the_last_mark_is_still_read() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let messages = root.path().join("messages");
    let kept = root.path().join("symbiosis.json");
    let first = finding(50, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    put(&messages, &first, 50);
    read_at(&messages, &kept, true);
    // Written half a minute before the mark, but listed only after it.
    let just = finding(80, "CIJMZQ", "CIJMZQ: listed after the reading");
    put(&messages, &just, 80);
    assert_eq!(
        read_at(&messages, &kept, true).posted,
        [just, first],
        "a file written as the last reading listed was never read"
    );
}

#[test]
fn a_mark_past_now_reads_the_week_again_and_a_file_ahead_moves_it_no_further_than_now() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let messages = root.path().join("messages");
    let kept = root.path().join("symbiosis.json");
    // Kept as this machine's clock ran five minutes fast, then stepped back.
    let fast = Kept {
        v: VERSION,
        through_ms: (NOW + 300) * 1000,
        ..Kept::default()
    };
    std::fs::write(&kept, serde_json::to_string(&fast).expect("json")).expect("a reading");
    let stepped = finding(200, "IKQ63G", "IKQ63G: written in the step back");
    put(&messages, &stepped, 200);
    let ahead = finding(30, "CIJMZQ", "CIJMZQ: a file dated hours ahead");
    put(&messages, &ahead, -2 * 3_600);
    assert_eq!(
        read_at(&messages, &kept, true).posted,
        [stepped, written(&ahead, 0)],
        "a file written while the clock stood behind the mark went unread, or one dated \
         ahead was taken as written after now"
    );
    let mark = serde_json::from_slice::<Kept>(&std::fs::read(&kept).expect("kept"))
        .expect("a reading")
        .through_ms;
    assert!(
        mark <= NOW * 1000,
        "a file dated ahead moved the mark past now, hiding what's written before it"
    );
}

#[test]
fn a_reading_that_cant_read_a_file_says_so_and_reads_it_again() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let messages = root.path().join("messages");
    let kept = root.path().join("symbiosis.json");
    assert!(
        read(&messages, NOW, &kept, Some("P9R1KI")).is_err(),
        "a mesh that can't be listed read as one with no findings"
    );
    // Torn before the newest, so the next reading reads it again.
    let torn = finding(200, "CIJMZQ", "CIJMZQ: torn as it was read");
    put_as(&messages, &format!("{}.json", torn.id), "{\"id\":", 200);
    let first = finding(50, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    put(&messages, &first, 50);
    // Broken an hour since, it's no message, and holds nothing back.
    put_as(&messages, "1795258800000-CIJMZQ-1-old.json", "{}", 3_600);
    let once = read_at(&messages, &kept, true);
    assert_eq!(
        (once.posted, once.unread),
        (vec![first.clone()], 1),
        "a file that couldn't be read went unsaid, or one long broken was counted"
    );
    put(&messages, &torn, 200);
    let again = read_at(&messages, &kept, true);
    assert_eq!(
        (again.posted, again.unread),
        (vec![torn, first], 0),
        "a file that couldn't be read wasn't read again once whole, or one long broken \
         still held the count"
    );
}

#[test]
fn a_days_folder_that_cant_be_listed_is_an_error() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let messages = root.path().join("messages");
    let kept = root.path().join("symbiosis.json");
    let day = messages.join("2026-11-20");
    put(&day, &finding(60, "IKQ63G", "IKQ63G: filed in a day"), 60);
    std::fs::set_permissions(&day, std::fs::Permissions::from_mode(0o000)).expect("shut");
    let reading = read(&messages, NOW, &kept, Some("P9R1KI"));
    std::fs::set_permissions(&day, std::fs::Permissions::from_mode(0o755)).expect("opened");
    assert!(
        reading.is_err(),
        "a day's folder that couldn't be listed read as holding no findings"
    );
    assert!(
        !kept.exists(),
        "a reading that failed kept a mark past what it missed"
    );
}

#[test]
fn a_finding_is_kept_past_the_mesh_while_its_messages_age_out() {
    let old = finding(10 * DAY, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    let answered = answer(9 * DAY, "A2VLJN", "A2VLJN: looking", &old);
    let chatter = sent(8 * DAY, "WCJQSG", "fyi", &[GROUP], "a week gone");
    let ancient = finding(30 * DAY, "IKQ63G", "IKQ63G: a month gone");
    let fixed = finding(31 * DAY, "IKQ63G", "IKQ63G: fixed a month ago");
    let landed = answer(29 * DAY, "A2VLJN", "Landed core #6000.", &fixed);
    // Only its sender withdraws a finding, so another's word leaves it open.
    let stray = finding(30 * DAY - 2, "CIJMZQ", "CIJMZQ: not another's to take back");
    let other = Posted {
        supersedes: Some(stray.id.clone()),
        ..sent(29 * DAY, "WCJQSG", "fyi", &[GROUP], "WCJQSG: never mind")
    };
    // Back after its fix landed, its thread stays whole, landing and all.
    let first = finding(40 * DAY, "IKQ63G", "IKQ63G finding for OSPHT4: y");
    let fix = answer(39 * DAY, "OSPHT4", "Landed core #6001.", &first);
    let again = answering(finding(2 * DAY, "IKQ63G", "IKQ63G: y is back"), &first);
    // Withdrawn by supersedes alone, which answers nothing by its re.
    let slip = finding(10 * DAY - 1, "CIJMZQ", "CIJMZQ: a slip");
    let taken = Posted {
        supersedes: Some(slip.id.clone()),
        ..sent(9 * DAY, "CIJMZQ", "fyi", &["@P9R1KI"], "CIJMZQ: never mind")
    };
    let kept = vec![
        fixed,
        ancient.clone(),
        landed,
        stray.clone(),
        other,
        first.clone(),
        fix.clone(),
        again.clone(),
        old.clone(),
        answered.clone(),
        chatter,
        slip.clone(),
        taken.clone(),
    ];
    let posted = kept_beside(kept, Vec::new(), NOW * 1000, &known(), "P9R1KI");
    assert_eq!(
        posted,
        [
            first.clone(),
            fix,
            ancient.clone(),
            stray.clone(),
            old.clone(),
            slip,
            answered,
            taken,
            again.clone(),
        ],
        "an open finding or its withdrawal left with the mesh's week, chatter stayed past \
         it, or a thread past four weeks was kept though it landed, or let go though \
         nothing closed it"
    );
    let ids: Vec<String> = open_findings(&posted, "P9R1KI", &known())
        .into_iter()
        .map(|one| one.posted.id)
        .collect();
    assert_eq!(
        ids,
        [first.id, ancient.id, stray.id, old.id, again.id],
        "a finding withdrawn a week ago came back, or one a month open went"
    );
}

#[test]
fn a_finding_open_past_a_day_is_filed_with_its_owner_until_its_fix_runs_here() {
    let old = finding(2 * DAY, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    let fixed = finding(2 * DAY - 1, "IKQ63G", "IKQ63G finding for OSPHT4: y");
    let unrun = finding(2 * DAY - 2, "CIJMZQ", "CIJMZQ, for KP0L6A: z");
    let unseen = finding(2 * DAY - 3, "CIJMZQ", "CIJMZQ, for OSPHT4: v");
    let apart = finding(2 * DAY - 4, "IKQ63G", "IKQ63G finding for KP0L6A: u");
    let notes = [
        answer(DAY, "OSPHT4", "OSPHT4 landed core #6000.", &fixed),
        answer(DAY, "KP0L6A", "KP0L6A landed core #6001.", &unrun),
        answer(DAY, "OSPHT4", "OSPHT4 landed core #6002.", &unseen),
        answer(DAY, "KP0L6A", "KP0L6A landed pi-packages #7.", &apart),
    ];
    // Past a day exactly, and a second short of one.
    let edge = finding(DAY, "IKQ63G", "IKQ63G finding for WCJQSG: a day");
    let young = finding(DAY - 1, "IKQ63G", "IKQ63G finding for WCJQSG: not quite");
    let new = finding(3_600, "IKQ63G", "IKQ63G finding for A2VLJN: w");
    let mut posted = vec![old, fixed, unrun, unseen, apart];
    posted.extend(notes);
    posted.extend([edge, young, new]);
    let found = open_findings(&posted, "P9R1KI", &known());
    let repos = Checkouts::from([
        ("core".to_owned(), "/nowhere".into()),
        ("pi-packages".to_owned(), "/nowhere".into()),
    ]);
    let change = |repo: &str, number| Named {
        repo: repo.to_owned(),
        number,
    };
    let core = |number| change("core", number);
    let text = as_misses(&found);
    let named = named_in(&text, &repos);
    assert_eq!(
        named,
        [
            (core(6000), NOW - DAY),
            (core(6001), NOW - DAY),
            (core(6002), NOW - DAY),
            (change("pi-packages", 7), NOW - DAY)
        ],
        "a landing note's changes weren't read as its finding's check, from when it came"
    );
    let findings = Findings {
        found,
        text,
        unread: None,
        unkept: None,
        orchestrator: "P9R1KI".to_owned(),
    };
    let judged = Judged {
        merged: &BTreeSet::from([core(6000), core(6001), core(6002), change("pi-packages", 7)]),
        unread: &BTreeSet::new(),
        unrun: &BTreeMap::from([
            (core(6001), "the last switch doesn't carry it"),
            (core(6002), "cadence can't see what runs here"),
        ]),
        here: "here",
    };
    let measure = findings.measured(&repos, &judged, NOW);
    assert_eq!(
        (measure.now, measure.target),
        (3.0, Some(0.0)),
        "a fix running here didn't close its finding, a merged one not yet running did, \
         one open under a day dragged, or one held by the hour's blindness counted"
    );
    assert!(
        measure.behind.len() == 4
            && measure.behind[0].ends_with(" · A2VLJN")
            && measure.behind[1].contains("doesn't carry it")
            && measure.behind[1].ends_with(" · KP0L6A")
            && held_unseen(&measure.behind[2])
            && measure.behind[2].ends_with(" · OSPHT4")
            && measure.behind[3].contains(": a day · WCJQSG"),
        "each finding past a day wasn't filed with its own owner, saying why, or one held \
         by what cadence can't see left the card or wasn't marked held: {:?}",
        measure.behind
    );
    assert!(
        measure.says.ends_with(
            "; 2 more held where cadence can't see it run; open: A2VLJN 2 (1 past a day), \
             KP0L6A 1 (1 past a day), WCJQSG 2 (1 past a day)"
        ),
        "each owner's open count wasn't said, or the findings held unseen weren't: {}",
        measure.says
    );
    said_beside(&findings, &measure, &|one| {
        one.measured(&repos, &judged, NOW)
    });
}

/// Asserts that `findings`, as `measure` read them, say a reading not kept
/// last on the card, counting as before, and judge none of a mesh unread.
fn said_beside(findings: &Findings, measure: &Measure, measured: &dyn Fn(&Findings) -> Measure) {
    let unkept = measured(&Findings {
        unkept: Some("not kept: shut".to_owned()),
        ..findings.clone()
    });
    assert_eq!(
        (unkept.says, unkept.now),
        (format!("{}; not kept: shut", measure.says), measure.now),
        "a reading not kept wasn't said last on the card, or changed the count"
    );
    let unread = measured(&Findings {
        unread: Some("the mesh's messages can't be listed".to_owned()),
        unkept: Some("not kept: shut".to_owned()),
        ..findings.clone()
    });
    assert!(
        unread.target.is_none() && unread.says.ends_with("so none judged); not kept: shut"),
        "a mesh that couldn't be read was judged, or a reading not kept went unsaid: {}",
        unread.says
    );
}

#[test]
fn a_finding_held_by_a_main_unread_or_a_change_unreadable_is_kept_apart() {
    let unread = finding(2 * DAY, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    let elsewhere = finding(2 * DAY - 1, "IKQ63G", "IKQ63G finding for OSPHT4: y");
    let numberless = finding(2 * DAY - 2, "IKQ63G", "IKQ63G finding for KP0L6A: z");
    let both = finding(2 * DAY - 3, "IKQ63G", "IKQ63G finding for WCJQSG: b");
    let chatty = finding(2 * DAY - 4, "IKQ63G", "IKQ63G finding for CIJMZQ: c");
    let bare = finding(2 * DAY - 5, "IKQ63G", "IKQ63G finding for A2VLJN: d");
    let posted = [
        unread.clone(),
        elsewhere.clone(),
        numberless.clone(),
        both.clone(),
        chatty.clone(),
        bare.clone(),
        answer(DAY, "A2VLJN", "Landed core #6000.", &unread),
        answer(DAY, "OSPHT4", "Landed mycelial-node #12.", &elsewhere),
        answer(DAY, "KP0L6A", "Landed the fix.", &numberless),
        answer(
            DAY,
            "WCJQSG",
            "Landed core #6001 and mycelial-node #13.",
            &both,
        ),
        answer(DAY, "CIJMZQ", "Landed core #6002.", &chatty),
        answer(DAY - 1, "IKQ63G", "Landed, thanks.", &chatty),
        answer(DAY, "A2VLJN", "Landed #6003.", &bare),
    ];
    let found = open_findings(&posted, "P9R1KI", &known());
    let findings = findings_of(found, "P9R1KI");
    let repos = Checkouts::from([("core".to_owned(), "/nowhere".into())]);
    let judged = Judged {
        merged: &BTreeSet::new(),
        unread: &BTreeSet::from(["core".to_owned()]),
        unrun: &BTreeMap::new(),
        here: "here",
    };
    let measure = findings.measured(&repos, &judged, NOW);
    let held = |measure: &Measure| measure.behind.iter().filter(|l| held_unseen(l)).count();
    assert!(
        (measure.now - 2.0).abs() < 1e-9
            && held(&measure) == 4
            && measure
                .says
                .contains("4 more held where cadence can't see it run"),
        "a finding held by a main cadence couldn't read, or by a landing note naming a \
         change in a repository it can't, was counted or left the card, or one whose note \
         names no change wasn't counted: {} {:?}",
        measure.says,
        measure.behind
    );
    // With core read, a part it can read that ran leaves the finding held
    // by the part it can't; one still merging stays its owner's, whatever
    // a note naming nothing beside it says.
    let merged = BTreeSet::from([6000, 6001].map(|number| Named {
        repo: "core".to_owned(),
        number,
    }));
    let read = Judged {
        merged: &merged,
        unread: &BTreeSet::new(),
        ..judged
    };
    let measure = findings.measured(&repos, &read, NOW);
    assert!(
        (measure.now - 3.0).abs() < 1e-9 && held(&measure) == 2,
        "a finding closed on the half of its fix cadence can read, or a note naming \
         nothing held one whose named fix hasn't merged: {} {:?}",
        measure.says,
        measure.behind
    );
    assert!(
        measure.behind.iter().any(|line| line.contains(
            "from IKQ63G: IKQ63G finding for \
             CIJMZQ: c · CIJMZQ"
        )),
        "the finding whose fix hasn't merged wasn't its owner's: {:?}",
        measure.behind
    );
}

#[test]
fn a_findings_own_words_never_read_as_the_hours_blindness() {
    // Each carries one of the hour's marks within the words a card keeps.
    let quoting = finding(
        2 * DAY,
        "IKQ63G",
        "IKQ63G finding for A2VLJN: drops turns, though cadence couldn't read why",
    );
    let merged = finding(
        2 * DAY - 1,
        "IKQ63G",
        "IKQ63G finding for KP0L6A: x, though its check core #1 merged, but cadence can't",
    );
    let found = open_findings(&[quoting, merged], "P9R1KI", &known());
    let findings = findings_of(found, "P9R1KI");
    let judged = Judged {
        merged: &BTreeSet::new(),
        unread: &BTreeSet::new(),
        unrun: &BTreeMap::new(),
        here: "here",
    };
    let measure = findings.measured(&Checkouts::new(), &judged, NOW);
    assert!(
        (measure.now - 2.0).abs() < 1e-9
            && measure.behind.len() == 2
            && !measure.behind.iter().any(|line| held_unseen(line))
            && [" · A2VLJN", " · KP0L6A"]
                .iter()
                .all(|owner| measure.behind.iter().any(|line| line.ends_with(owner))),
        "a finding quoting the hour's words was held as its blindness: {:?}",
        measure.behind
    );
}

#[test]
fn a_look_counts_a_finding_naming_no_owner_as_the_orchestrators() {
    // Its landing note names a change not yet merged, so only matching its
    // line by the owner's first word keeps it counted.
    let unowned = finding(2 * DAY, "IKQ63G", "IKQ63G: the relay drops a turn");
    let note = answer(DAY, "A2VLJN", "Landed core #6000.", &unowned);
    let found = open_findings(&[unowned, note], "the orchestrator", &known());
    let findings = findings_of(found, "the orchestrator");
    let judged = Judged {
        merged: &BTreeSet::new(),
        unread: &BTreeSet::new(),
        unrun: &BTreeMap::new(),
        here: "here",
    };
    let repos = Checkouts::from([("core".to_owned(), "/nowhere".into())]);
    let measure = findings.measured(&repos, &judged, NOW);
    assert!(
        (measure.now - 1.0).abs() < 1e-9
            && measure.behind.len() == 1
            && measure.behind[0].ends_with(" · the orchestrator"),
        "a look read a finding naming no owner as closed: {} {:?}",
        measure.says,
        measure.behind
    );
}

#[test]
fn only_a_word_shaped_like_a_repository_names_one_cadence_cant_read() {
    let repos = Checkouts::from([
        ("core".to_owned(), "/nowhere".into()),
        ("harness".to_owned(), "/nowhere".into()),
    ]);
    for note in [
        "Landed core #6000, fixes #5990.",
        "Landed core #6000 (closes #5990).",
        "Landed core #6000, see #5990/#5991.",
        "Landed: #6000",
        "Landed `core` #6000.",
        "Landed this #6000",
        "Landed agentic-harness.pi #1958.",
        "Landed agentic-harness-pi #1958.",
        "Landed agentic-harness #1958.",
        "Landed Jitsusama/core.nix#6000.",
        "Landed quay/wharf#2507636.",
    ] {
        assert!(
            !names_unreadable(note, &repos),
            "{note:?} read as naming a repository cadence can't read"
        );
    }
    for note in [
        "Landed mycelial-node #12.",
        "Landed core #6001 and `mycelial-node` #13.",
        "Landed Jitsusama/mycelial-node#12.",
    ] {
        assert!(
            names_unreadable(note, &repos),
            "{note:?} didn't read as naming a repository cadence can't read"
        );
    }
    // Each way of naming core's change is read as core's, the mesh's group
    // for it included, so its finding closes once it runs.
    for note in [
        "Landed `core` #6000.",
        "Landed Jitsusama/core.nix#6000.",
        "Landed core.nix #6000.",
        "Landed core-nix #6000.",
        "Landed #repo/core-nix #6000.",
    ] {
        assert_eq!(
            named(note, &repos),
            [Named {
                repo: "core".to_owned(),
                number: 6000
            }],
            "{note:?} wasn't read as naming core #6000"
        );
    }
}

#[test]
fn a_regression_beneath_a_finding_held_as_the_hours_blindness_counts() {
    let held = finding(3 * DAY, "IKQ63G", "IKQ63G finding for OSPHT4: y");
    let posted = [
        held.clone(),
        answer(3 * DAY - 60, "OSPHT4", "Landed mycelial-node #12.", &held),
        answering(
            finding(2 * DAY, "CIJMZQ", "CIJMZQ finding for OSPHT4: it's back"),
            &held,
        ),
    ];
    let found = open_findings(&posted, "P9R1KI", &known());
    let findings = findings_of(found, "P9R1KI");
    let judged = Judged {
        merged: &BTreeSet::new(),
        unread: &BTreeSet::new(),
        unrun: &BTreeMap::new(),
        here: "here",
    };
    let repos = Checkouts::from([("core".to_owned(), "/nowhere".into())]);
    let measure = findings.measured(&repos, &judged, NOW);
    assert!(
        (measure.now - 1.0).abs() < 1e-9
            && measure
                .says
                .contains("1 more held where cadence can't see it run")
            && measure
                .behind
                .iter()
                .any(|line| line.contains("it's back · OSPHT4") && !held_unseen(line)),
        "a regression after a fix cadence can't see run went unseen: {} {:?}",
        measure.says,
        measure.behind
    );
}

#[test]
fn a_follow_up_beneath_a_fix_the_hour_cant_look_at_stays_folded() {
    let root = finding(3 * DAY, "IKQ63G", "IKQ63G finding for OSPHT4: y");
    let posted = [
        root.clone(),
        answer(3 * DAY - 60, "OSPHT4", "Landed core #6000.", &root),
        answering(
            finding(2 * DAY, "CIJMZQ", "CIJMZQ finding for OSPHT4: still"),
            &root,
        ),
    ];
    let found = open_findings(&posted, "P9R1KI", &known());
    let findings = findings_of(found, "P9R1KI");
    let repos = Checkouts::from([("core".to_owned(), "/nowhere".into())]);
    let fix = Named {
        repo: "core".to_owned(),
        number: 6000,
    };
    let (none, merged) = (BTreeSet::new(), BTreeSet::from([fix.clone()]));
    let (all_read, main_unread) = (BTreeSet::new(), BTreeSet::from(["core".to_owned()]));
    let (all_run, hosts_unlisted) = (
        BTreeMap::new(),
        BTreeMap::from([(fix, "cadence can't list the pi hosts")]),
    );
    // A main unread, or a listing that failed this hour: its fix may still
    // be on its way, so the follow-up's owner isn't asked of it.
    for judged in [
        Judged {
            merged: &none,
            unread: &main_unread,
            unrun: &all_run,
            here: "here",
        },
        Judged {
            merged: &merged,
            unread: &all_read,
            unrun: &hosts_unlisted,
            here: "here",
        },
    ] {
        let measure = findings.measured(&repos, &judged, NOW);
        assert!(
            measure.now.abs() < 1e-9
                && !measure
                    .behind
                    .iter()
                    .any(|line| line.contains("still · OSPHT4")),
            "a follow-up counted on its own while the hour couldn't look at its fix: {} {:?}",
            measure.says,
            measure.behind
        );
    }
}

#[test]
fn a_hold_no_reading_mends_lasts_and_one_a_reading_mends_passes() {
    let held =
        |reason: &str| format!("ab12 from IKQ63G: y{HELD}core #6000{UNRUN}{reason} · OSPHT4");
    // The reasons as the judging gives them, not the list they are kept
    // in: one dropped from the list would pass unseen by a test of it.
    for lasting in ["cadence can't tell what a pi host loads", NOT_TURNED] {
        let lasting = held(lasting);
        assert!(
            held_for_good(&lasting) && held_unseen(&lasting),
            "a hold no reading mends passed: {lasting}"
        );
    }
    // A hold that lasts closes its owner's ask, and only one said as
    // the hour's own blindness is never put to them again, so one worded
    // otherwise would be closed and filed anew every hour.
    for lasting in LASTING {
        assert!(
            lasting.starts_with(UNSEEN),
            "a hold that lasts isn't said as the hour's own: {lasting}"
        );
    }
    for passing in [
        NOT_FETCHED,
        "cadence can't tell whether a pi host applied it",
        "cadence can't tell when the harness carrying it was installed",
        "cadence can't list the pi hosts",
        "cadence can't see what runs here",
        "cadence can't find its merge",
    ] {
        assert!(
            !held_for_good(&held(passing)) && held_unseen(&held(passing)),
            "a hold a reading mends lasted: {passing}"
        );
    }
}

#[test]
fn a_regression_beneath_a_fix_no_reading_shows_running_counts() {
    let root = finding(3 * DAY, "IKQ63G", "IKQ63G finding for OSPHT4: y");
    let posted = [
        root.clone(),
        answer(3 * DAY - 60, "OSPHT4", "Landed core #6000.", &root),
        answering(
            finding(2 * DAY, "CIJMZQ", "CIJMZQ finding for OSPHT4: it's back"),
            &root,
        ),
    ];
    let found = open_findings(&posted, "P9R1KI", &known());
    let findings = findings_of(found, "P9R1KI");
    let fix = Named {
        repo: "core".to_owned(),
        number: 6000,
    };
    let merged = BTreeSet::from([fix.clone()]);
    let unrun = BTreeMap::from([(fix, "cadence can't tell what a pi host loads")]);
    let repos = Checkouts::from([("core".to_owned(), "/nowhere".into())]);
    // Core's main unread this hour, as another line's walk failing leaves
    // it, hides nothing of a fix already known merged.
    for unread in [BTreeSet::new(), BTreeSet::from(["core".to_owned()])] {
        let judged = Judged {
            merged: &merged,
            unread: &unread,
            unrun: &unrun,
            here: "here",
        };
        let measure = findings.measured(&repos, &judged, NOW);
        assert!(
            (measure.now - 1.0).abs() < 1e-9
                && measure
                    .behind
                    .iter()
                    .any(|line| line.contains("it's back · OSPHT4") && !held_unseen(line)),
            "a regression beneath a fix no reading will show running went unseen, its main \
             unread {}: {} {:?}",
            !unread.is_empty(),
            measure.says,
            measure.behind
        );
    }
}

#[test]
fn a_lasting_part_holds_no_finding_while_the_rest_of_its_fix_waits() {
    let core = |number| Named {
        repo: "core".to_owned(),
        number,
    };
    let root = finding(3 * DAY, "IKQ63G", "IKQ63G finding for OSPHT4: y");
    let posted = [
        root.clone(),
        answer(
            3 * DAY - 60,
            "OSPHT4",
            "Landed core #6000 and core #6001.",
            &root,
        ),
    ];
    let found = open_findings(&posted, "P9R1KI", &known());
    let findings = findings_of(found, "P9R1KI");
    let repos = Checkouts::from([("core".to_owned(), "/nowhere".into())]);
    let lasting = "cadence can't tell what a pi host loads";
    let blind = "cadence can't list the pi hosts";
    // One part not merged yet, beside one held for good or for the hour,
    // then both merged with the other waiting on a switch or a reset:
    // either way the owner still owes something, and is asked.
    for (merged, unrun) in [
        (
            BTreeSet::from([core(6000)]),
            BTreeMap::from([(core(6000), lasting)]),
        ),
        (
            BTreeSet::from([core(6000)]),
            BTreeMap::from([(core(6000), blind)]),
        ),
        (
            BTreeSet::from([core(6000), core(6001)]),
            BTreeMap::from([
                (core(6000), lasting),
                (core(6001), "the last switch doesn't carry it"),
            ]),
        ),
        (
            BTreeSet::from([core(6000), core(6001)]),
            BTreeMap::from([
                (core(6000), blind),
                (core(6001), "a pi host failed and waits on a reset"),
            ]),
        ),
    ] {
        let judged = Judged {
            merged: &merged,
            unread: &BTreeSet::new(),
            unrun: &unrun,
            here: "here",
        };
        let measure = findings.measured(&repos, &judged, NOW);
        assert!(
            (measure.now - 1.0).abs() < 1e-9
                && measure.behind.iter().any(|line| line.contains(" · OSPHT4")
                    && !held_for_good(line)
                    && !held_unseen(line)),
            "a part cadence can't see held a finding whose fix still waits: {} {:?}",
            measure.says,
            measure.behind
        );
    }
    // Both merged, one held for good and one for the hour: the hour's
    // speaks, so one failed listing closes no drag.
    let merged = BTreeSet::from([core(6000), core(6001)]);
    let unrun = BTreeMap::from([(core(6000), lasting), (core(6001), blind)]);
    let judged = Judged {
        merged: &merged,
        unread: &BTreeSet::new(),
        unrun: &unrun,
        here: "here",
    };
    let measure = findings.measured(&repos, &judged, NOW);
    assert!(
        measure
            .behind
            .iter()
            .any(|line| held_unseen(line) && !held_for_good(line)),
        "a lasting part spoke over one an hour mends: {:?}",
        measure.behind
    );
}

#[test]
fn a_fix_is_walked_for_from_its_earliest_note_however_late_one_came() {
    let first = finding(2 * DAY, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    let sent_sooner = jiff::Timestamp::from_second(NOW - 3 * DAY).expect("a time");
    let posted = [
        first.clone(),
        answer(DAY, "A2VLJN", "Landed core #6000.", &first),
        Posted {
            at: Some(sent_sooner.to_string()),
            ..answer(DAY - 3_600, "A2VLJN", "Landed core #6010 too.", &first)
        },
    ];
    let found = open_findings(&posted, "P9R1KI", &known());
    assert_eq!(
        found[0].landed_at,
        Some((NOW - 3 * DAY) * 1000),
        "a note written here later but sent sooner didn't move the walk back"
    );
}

#[test]
fn a_fix_relayed_late_is_walked_for_from_when_it_was_sent() {
    let stamped = |at: &str| Posted {
        at: Some(at.to_owned()),
        ..sent(0, "A2VLJN", "fyi", &[GROUP], "Landed core #6000.")
    };
    let three_days = jiff::Timestamp::from_second(NOW - 3 * DAY).expect("a time");
    assert_eq!(
        could_merge_from(&stamped(&three_days.to_string())),
        (NOW - 3 * DAY) * 1000,
        "a note relayed three days late was walked for from when it was written here"
    );
    let ahead = jiff::Timestamp::from_second(NOW + 3_600).expect("a time");
    assert_eq!(
        could_merge_from(&stamped(&ahead.to_string())),
        NOW * 1000,
        "a sender's fast clock moved the walk past when the note was written"
    );
    let long_ago = jiff::Timestamp::from_second(NOW - 90 * DAY).expect("a time");
    assert_eq!(
        could_merge_from(&stamped(&long_ago.to_string())),
        (NOW - KEPT_FOR) * 1000,
        "a sender's stamp walked a main further back than a finding is kept"
    );
    assert_eq!(
        could_merge_from(&stamped("not a time")),
        NOW * 1000,
        "a stamp that doesn't parse moved the walk"
    );
}

#[test]
fn a_kept_reading_that_wont_parse_judges_none_and_an_older_one_keeps_its_findings() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let messages = root.path().join("messages");
    std::fs::create_dir_all(&messages).expect("a folder");
    let kept = root.path().join("symbiosis.json");
    std::fs::write(&kept, r#"{"v":2,"posted":["#).expect("a torn reading");
    assert!(
        read(&messages, NOW, &kept, Some("P9R1KI")).is_err(),
        "a torn reading was read anew, dropping what only it held"
    );
    // Older than the mesh's week, a finding only the kept reading holds.
    let old = finding(10 * DAY, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    let older = serde_json::json!({"v": 1, "through_ms": NOW * 1000, "posted": [old.clone()]});
    std::fs::write(&kept, older.to_string()).expect("an older reading");
    assert_eq!(
        read_at(&messages, &kept, true).posted,
        std::slice::from_ref(&old),
        "a reading of another version dropped the findings only it held"
    );
}

#[test]
fn a_findings_landing_note_is_walked_for_and_held_while_its_main_is_unread() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let first = finding(2 * DAY, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    let posted = [
        first.clone(),
        answer(DAY, "A2VLJN", "Landed core #6000.", &first),
    ];
    let found = open_findings(&posted, "P9R1KI", &known());
    let findings = findings_of(found, "P9R1KI");
    // No core mirror is kept here, so the walk the note asks for fails.
    let (_, measure) = super::super::checked_beside("", root.path(), &[], "", Some(&findings), NOW)
        .expect("judged");
    let measure = measure.expect("the findings measured");
    assert!(
        measure.now == 0.0
            && measure.behind.len() == 1
            && measure.behind[0].contains("cadence couldn't read core's main"),
        "a finding's landing note wasn't walked for, so its finding counted as unlanded: {:?}",
        measure.behind
    );
}

#[test]
fn an_answer_off_the_group_written_before_its_finding_still_counts() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let messages = root.path().join("messages");
    let kept = root.path().join("symbiosis.json");
    let first = finding(600, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    let slip = finding(590, "CIJMZQ", "CIJMZQ: a slip");
    // Each written here before the finding it settles, as one relayed late.
    let landed = answering(
        sent(500, "A2VLJN", "fyi", &["@IKQ63G"], "Landed core #6000."),
        &first,
    );
    let taken = Posted {
        supersedes: Some(slip.id.clone()),
        ..sent(500, "CIJMZQ", "fyi", &["@P9R1KI"], "CIJMZQ: never mind")
    };
    put(&messages, &landed, 300);
    put(&messages, &taken, 300);
    read_at(&messages, &kept, true);
    put(&messages, &first, 100);
    put(&messages, &slip, 100);
    let posted = read_at(&messages, &kept, true).posted;
    let found = open_findings(&posted, "P9R1KI", &known());
    assert!(
        found.len() == 1 && found[0].landed == ["Landed core #6000."],
        "an answer off the group written before its finding was lost: {found:?}"
    );
}

#[test]
fn a_file_moved_away_holds_the_mark_and_one_unreadable_holds_the_count() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let gone = root.path().join("1795262340000-IKQ63G-1-x.json");
    let at = (NOW - 60) * 1000;
    let moved = opened(
        vec![(gone, "1795262340000-IKQ63G-1-x.json".to_owned(), at)],
        NOW * 1000,
        at - 1000,
    );
    assert_eq!(
        (moved.through_ms, moved.unread),
        (at, 0),
        "a file moved since it was listed was counted unread, or let the mark pass it"
    );
    let expired = opened(
        vec![(
            root.path().join("1794657600000-IKQ63G-1-y.json"),
            "1794657600000-IKQ63G-1-y.json".to_owned(),
            (NOW - WITHIN + 60) * 1000,
        )],
        NOW * 1000,
        0,
    );
    assert_eq!(
        expired.through_ms,
        (NOW - WITHIN + 60) * 1000,
        "a file expired at the week's end held the next reading back to it"
    );
    let one = finding(30, "IKQ63G", "IKQ63G: shut");
    put(root.path(), &one, 30);
    let path = root.path().join(format!("{}.json", one.id));
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).expect("shut");
    let shut = opened(
        vec![(path, format!("{}.json", one.id), (NOW - 30) * 1000)],
        NOW * 1000,
        0,
    );
    assert_eq!(
        (shut.unread, shut.through_ms),
        (1, (NOW - 30) * 1000),
        "a file that can't be opened wasn't counted unread and held to"
    );
}

#[test]
fn a_reading_not_kept_is_said_in_the_hours_findings() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let messages = root.path().join("mesh-workflow/messages");
    put(&messages, &finding(60, "IKQ63G", "IKQ63G: unkept"), 60);
    let shut = root.path().join("shut");
    std::fs::create_dir_all(&shut).expect("a folder");
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o555)).expect("shut");
    let unkept = findings(root.path(), &shut, NOW, Some("P9R1KI")).and_then(|one| one.unkept);
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o755)).expect("opened");
    let kept = findings(root.path(), &shut, NOW, Some("P9R1KI")).and_then(|one| one.unkept);
    assert!(
        unkept.is_some_and(|why| why.starts_with("not kept, so until it is")) && kept.is_none(),
        "a reading that couldn't be kept didn't say so, or one kept said it wasn't"
    );
}

#[test]
fn a_file_unread_holds_the_mark_back_behind_a_newer_one_read() {
    // Two hours behind the newest, past the hour of slack the next
    // reading takes anyway, so only holding the mark back reads it again.
    let root = tempfile::tempdir().expect("a scratch folder");
    let listed = |one: &Posted, ago: i64| {
        let name = format!("{}.json", one.id);
        (root.path().join(&name), name, (NOW - ago) * 1000)
    };
    let newer = finding(30, "IKQ63G", "IKQ63G: newer");
    put(root.path(), &newer, 30);
    let shut = finding(7_200, "IKQ63G", "IKQ63G: shut");
    put(root.path(), &shut, 7_200);
    let (path, ..) = listed(&shut, 7_200);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).expect("shut");
    // Never written, so it reads as moved since it was listed.
    let gone = finding(7_300, "IKQ63G", "IKQ63G: moved away");
    for (unread, ago, why) in [
        (listed(&gone, 7_300), 7_300, "moved away"),
        (listed(&shut, 7_200), 7_200, "shut"),
    ] {
        let read = opened(vec![unread, listed(&newer, 30)], NOW * 1000, 0);
        assert_eq!(
            (read.through_ms, read.posted.len()),
            ((NOW - ago) * 1000, 1),
            "a file {why} two hours before the newest let the mark pass it"
        );
    }
}

#[test]
fn a_file_dated_ahead_ages_from_when_it_was_first_written_here() {
    let one = finding(0, "IKQ63G", "IKQ63G finding for A2VLJN: x");
    let kept = vec![written(&one, 3_600)];
    let posted = kept_beside(kept, vec![written(&one, 0)], NOW * 1000, &known(), "P9R1KI");
    assert_eq!(
        posted,
        [written(&one, 3_600)],
        "a file opened again moved its finding's age to now"
    );
}

#[test]
fn a_kept_reading_that_cant_be_read_is_an_error() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let messages = root.path().join("messages");
    put(&messages, &finding(60, "IKQ63G", "IKQ63G: x"), 60);
    let kept = root.path().join("symbiosis.json");
    std::fs::create_dir(&kept).expect("a folder where the reading goes");
    assert!(
        read(&messages, NOW, &kept, Some("P9R1KI")).is_err(),
        "a kept reading that couldn't be read was taken for none"
    );
}

#[test]
fn only_plain_files_are_read() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let messages = root.path().join("messages");
    let first = finding(60, "IKQ63G", "IKQ63G: x");
    put(&messages, &first, 60);
    std::os::unix::fs::symlink("/dev/zero", messages.join("1795262390000-CIJMZQ-1-z.json"))
        .expect("a link");
    std::fs::create_dir(messages.join("1795262390000-CIJMZQ-1-d.json")).expect("a folder");
    let kept = root.path().join("symbiosis.json");
    let read = read_at(&messages, &kept, true);
    assert_eq!(
        (read.posted, read.unread),
        (vec![first], 0),
        "a link or a folder named as a message was read"
    );
}

#[test]
fn a_look_reads_the_mesh_only_where_the_hour_keeps_it() {
    let account = tempfile::tempdir().expect("a scratch folder");
    let root = account.path().join("harness");
    let folder = account.path().join("cadence");
    let messages = root.join("mesh-workflow/messages");
    let one = finding(60, "IKQ63G", "IKQ63G: x");
    put(&messages, &one, 60);
    std::fs::create_dir_all(&folder).expect("a folder");
    let kept = folder.join("symbiosis.json");
    let now = jiff::Timestamp::now().as_second();
    assert!(
        findings(&root, &folder, now, None).is_none(),
        "a look with no reading kept read the mesh"
    );
    put_as(&folder, "symbiosis.json", "{}", NOW - now + 3 * 3_600);
    assert!(
        findings(&root, &folder, now, None).is_none(),
        "a look read the mesh past a reading no hour keeps"
    );
    std::fs::write(&kept, "{}").expect("kept now");
    let look = findings(&root, &folder, now, None).expect("a look at a kept reading");
    assert_eq!(
        look.orchestrator, "the orchestrator",
        "a look said a finding naming no owner as nobody's"
    );
}
