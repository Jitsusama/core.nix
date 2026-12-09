//! What a typed resume's line says in each state it ends in, and what
//! is read of the stops and marks beside it.

use std::fs;
use std::path::PathBuf;

use serde_json::json;

use super::{Beside, Took, Typed, after, line, refused_here};

/// Nothing standing beside a resume, and nothing unread.
static ALONE: Beside = Beside {
    narrower: 0,
    unread: None,
    held: false,
};

fn took(machine: &str, failed: &[&str]) -> Took {
    Took {
        machine: machine.to_owned(),
        failed: failed.iter().map(|why| (*why).to_owned()).collect(),
        recorded: true,
        reached: true,
        realm: None,
    }
}

/// What a resume came to with a plan read and no stop standing.
/// The command undoes then, so with nothing undone it has nothing
/// left to say either; the cases give the line what is left there
/// all the same, since it is held over its fields, not the
/// command's reach.
fn typed<'a>(resumed: &'a [String], undone: &'a [Took], left: &'a [String]) -> Typed<'a> {
    Typed {
        resumed,
        undone,
        left,
        unplanned: None,
        refused: &[],
        stands: None,
        beside: &ALONE,
        unkept: None,
    }
}

/// A state folder of its own for the case `name`, its stops' made.
fn state(name: &str) -> PathBuf {
    let state = std::env::temp_dir().join(format!("pineapple-typed-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&state);
    fs::create_dir_all(state.join("stops")).expect("a scratch folder is made");
    state
}

#[test]
fn a_resume_that_left_nothing_says_agents_carry_on() {
    let ids = ["stop-all-1".to_owned()];
    let whole = [took("here", &[])];
    assert_eq!(
        (
            line(&typed(&ids, &whole, &[])),
            line(&typed(&[], &whole, &[])),
            line(&typed(&ids, &[], &[])),
        ),
        (
            "resumed stop-all-1; resuming every session on here; agents carry on within a \
             minute\n"
                .to_owned(),
            "resuming every session on here; agents carry on within a minute\n".to_owned(),
            "resumed stop-all-1; agents carry on within a minute\n".to_owned(),
        ),
        "an undo taken whole, one with no record to mark, and one a look took first \
         each end on agents carrying on"
    );
    let unmarked = [took(
        "here",
        &["couldn't write down what was undone: no room"],
    )];
    assert_eq!(
        line(&typed(&ids, &unmarked, &[])),
        "resumed stop-all-1; resuming every session on here; here couldn't write down \
         what was undone: no room, tried again each minute; agents carry on within a \
         minute\n",
        "an undo taken whole that only couldn't be written down holds no agent, so \
         none is said left behind"
    );
}

#[test]
fn a_resume_that_left_a_step_says_only_other_agents_carry_on() {
    let ids = ["stop-all-1".to_owned()];
    let stuck = [took("here", &["couldn't thaw work-1.scope: refused"])];
    let left = ["work-1.scope frozen".to_owned()];
    let unkept = Typed {
        unkept: Some("couldn't keep the resume: no room"),
        unplanned: Some("/etc/pause.json: no\nsuch file"),
        ..typed(&ids, &[], &left)
    };
    assert_eq!(
        (line(&typed(&ids, &stuck, &[])), line(&unkept)),
        (
            "resumed stop-all-1; resuming every session on here; here couldn't thaw \
             work-1.scope: refused, tried again each minute; other agents carry on \
             within a minute\n"
                .to_owned(),
            "resumed stop-all-1; still work-1.scope frozen, left to the daemon where it \
             read a plan, as none could be read here (/etc/pause.json: no such file); \
             couldn't keep the resume: no room; other agents carry on within a minute\n"
                .to_owned(),
        ),
        "what a step left holds isn't said to carry on, whether this resume's undo \
         left it or no plan was read here to undo it by, which leaves it to the \
         daemon, with why none was read, on the one line"
    );
    assert_eq!(
        line(&Typed {
            unkept: Some("couldn't keep the resume: no room"),
            ..typed(&ids, &[], &[])
        }),
        "resumed stop-all-1; couldn't keep the resume: no room; agents carry on within \
         a minute\n",
        "a resume that only couldn't be kept left nothing held, so agents carry on"
    );
    let both = [took(
        "here",
        &[
            "couldn't thaw work-1.scope: refused",
            "couldn't write down what was undone: no room",
        ],
    )];
    assert!(
        line(&typed(&ids, &both, &[])).ends_with("; other agents carry on within a minute\n"),
        "a step that holds something does beside the one that only couldn't be \
         written down"
    );
}

#[test]
fn a_resume_under_a_stop_on_everything_that_stands_says_agents_stay_stopped() {
    let ids = ["stop-all-1".to_owned()];
    let left = ["work-1.scope frozen".to_owned()];
    let stood = |undone: &[Took], left: &[String]| {
        line(&Typed {
            stands: Some("stop-all-2"),
            ..typed(&ids, undone, left)
        })
    };
    assert_eq!(
        (stood(&[], &left), stood(&[], &[])),
        (
            "resumed stop-all-1; still work-1.scope frozen; stop-all-2 still stands, so \
             agents stay stopped at least until it is resumed too\n"
                .to_owned(),
            "resumed stop-all-1; stop-all-2 still stands, so agents stay stopped at least \
             until it is resumed too\n"
                .to_owned(),
        ),
        "no agent carries on while another stop on everything stands, and what is \
         left is said bare"
    );
    assert_eq!(
        line(&Typed {
            stands: Some("stop-all-2"),
            unplanned: Some("no plan"),
            ..typed(&ids, &[], &left)
        }),
        stood(&[], &left),
        "and bare too where no plan was read here, as under a stop on everything \
         said elsewhere: nothing is said left to the daemon while that stop stands"
    );
    let stuck = [
        took("here", &["couldn't thaw work-1.scope: refused"]),
        Took {
            recorded: false,
            ..took("mac", &["couldn't resume there: refused"])
        },
    ];
    assert_eq!(
        (stood(&stuck, &[]), stood(&[took("here", &[])], &[])),
        (
            "resumed stop-all-1; thawing every session on here; here couldn't thaw \
             work-1.scope: refused; mac couldn't resume there: refused; stop-all-2 still \
             stands, so agents stay stopped at least until it is resumed too\n"
                .to_owned(),
            "resumed stop-all-1; thawing every session on here; stop-all-2 still stands, \
             so agents stay stopped at least until it is resumed too\n"
                .to_owned(),
        ),
        "an undo taken under a stop that stands, as one said elsewhere or said since, \
         is said to thaw and no more, and each step left is said without a minute's \
         try, or that agents run on"
    );
}

#[test]
fn a_resume_beside_a_stop_that_may_stand_unseen_says_agents_may_stay_stopped() {
    let ids = ["stop-all-1".to_owned()];
    let unseen = Beside {
        narrower: 0,
        unread: Some("the stops' folder: Permission\ndenied (os error 13)".to_owned()),
        held: false,
    };
    let may = "; a stop that couldn't be read here may stand still, so agents may stay \
               stopped\n";
    assert_eq!(
        line(&Typed {
            beside: &unseen,
            ..typed(&ids, &[took("here", &[])], &[])
        }),
        "resumed stop-all-1; resuming every session on here; a stop that couldn't be \
         read here may stand still (the stops' folder: Permission denied (os error \
         13)), so agents may stay stopped\n",
        "where the stops couldn't all be read, one on everything may stand, so no \
         agent is said to carry on, and what went unread is named on the one line, \
         for Joel to find"
    );
    let unread = [
        took(
            "here",
            &[
                "couldn't read its stop's record, which holds again if it reads as \
                 standing: Input/output error",
            ],
        ),
        Took {
            recorded: false,
            ..took("mac", &["its stop's record here can't be read"])
        },
    ];
    let unlisted = [
        took(
            "here",
            &[
                "its stop's record wasn't listed and reads as standing, so it holds \
                 again once listed",
            ],
        ),
        Took {
            recorded: false,
            ..took("mac", &["its stop's record here reads as standing"])
        },
    ];
    assert_eq!(
        (
            line(&typed(&ids, &unread, &[])),
            line(&typed(&[], &unlisted, &[]))
        ),
        (
            format!(
                "resumed stop-all-1; resuming every session on here; here couldn't read \
                 its stop's record, which holds again if it reads as standing: \
                 Input/output error, and no look tries again until that record reads \
                 as resumed, or is taken away, which undoes what it holds here alone; \
                 mac its stop's record here can't be read, and no look tries again \
                 until that record reads as resumed{may}"
            ),
            format!(
                "resuming every session on here; here its stop's record wasn't listed \
                 and reads as standing, so it holds again once listed, and no look \
                 tries again until the stops' folder lists; mac its stop's record here \
                 reads as standing, and no look tries again until the stops' folder \
                 lists and that record reads as resumed{may}"
            ),
        ),
        "an undo whose own stop's record couldn't be read, or reads as standing \
         unlisted, is of a stop on everything that may stand: no look undoes before \
         what each step is said to wait on, which taking a record away brings only \
         for this machine's own, and one that reads it standing holds \
         every agent again"
    );
    assert!(
        line(&Typed {
            stands: Some("stop-all-2"),
            beside: &unseen,
            ..typed(&ids, &[], &[])
        })
        .ends_with(
            "; stop-all-2 still stands, so agents stay stopped at least until it \
                    is resumed too\n"
        ),
        "a stop on everything that is seen to stand is said ahead of one that may"
    );
    assert_eq!(
        line(&Typed {
            stands: Some("stop-all-2"),
            ..typed(&ids, &unread, &[])
        }),
        "resumed stop-all-1; thawing every session on here; here couldn't read its \
         stop's record, which holds again if it reads as standing: Input/output \
         error; mac its stop's record here can't be read; stop-all-2 still stands, so \
         agents stay stopped at least until it is resumed too\n",
        "and under it such a step is said bare, as each step a thaw left is"
    );
}

#[test]
fn a_resume_beside_a_stop_on_less_says_what_it_names_stays_stopped() {
    let ids = ["slack:C1:1.0".to_owned()];
    let (one, two) = (beside(1, None), beside(2, None));
    let stuck = [took("here", &["couldn't thaw work-1.scope: refused"])];
    assert_eq!(
        (
            line(&Typed {
                beside: &one,
                ..typed(&ids, &[], &[])
            }),
            line(&Typed {
                beside: &two,
                ..typed(&ids, &stuck, &[])
            }),
        ),
        (
            "resumed slack:C1:1.0; 1 other stop still stands, so what it names stays \
             stopped; other agents carry on within a minute\n"
                .to_owned(),
            "resumed slack:C1:1.0; resuming every session on here; here couldn't thaw \
             work-1.scope: refused, tried again each minute; 2 other stops still \
             stand, so what they name stays stopped; other agents carry on within a \
             minute\n"
                .to_owned(),
        ),
        "a live stop on less than everything that stands after the resume holds \
         what it names, so only other agents are said to carry on, however many \
         stand and whatever the undo left"
    );
    assert!(
        line(&Typed {
            stands: Some("stop-all-2"),
            beside: &one,
            ..typed(&ids, &[], &[])
        })
        .ends_with(
            "; stop-all-2 still stands, so agents stay stopped at least until it \
                    is resumed too\n"
        ),
        "under a stop on everything that stands, one on less is beside the point"
    );
}

/// `narrower` stops on less standing beside a resume, and what went
/// `unread`.
fn beside(narrower: usize, unread: Option<&str>) -> Beside {
    Beside {
        narrower,
        unread: unread.map(str::to_owned),
        held: false,
    }
}

#[test]
fn a_resume_beside_a_stop_on_less_and_one_unread_says_both() {
    let ids = ["slack:C1:1.0".to_owned()];
    let both = beside(2, Some("stops/b.json: Input/output error (os error 5)"));
    assert_eq!(
        line(&Typed {
            beside: &both,
            ..typed(&ids, &[], &[])
        }),
        "resumed slack:C1:1.0; 2 other stops still stand, so what they name stays \
         stopped; a stop that couldn't be read here may stand still (stops/b.json: \
         Input/output error (os error 5)), so other agents may stay stopped too\n",
        "the stops on less that stand are counted though another went unread, so \
         Joel isn't left to think only the unread one may hold anything"
    );
    let listed = "its stop's record wasn't listed and reads as standing, so it holds \
                  again once listed";
    let mixed = [
        took("here", &["couldn't thaw work-1.scope: refused", listed]),
        Took {
            recorded: false,
            ..took("mac", &["couldn't resume there: refused"])
        },
    ];
    assert_eq!(
        line(&Typed {
            beside: &beside(1, None),
            ..typed(&ids, &mixed, &[])
        }),
        format!(
            "resumed slack:C1:1.0; resuming every session on here; here couldn't thaw \
             work-1.scope: refused, {listed}, and no look tries again until the \
             stops' folder lists; mac couldn't resume there: refused, and no look tries \
             again while a stop's record here is unread or reads as standing; 1 other \
             stop still stands, so what it names stays stopped; a stop that couldn't \
             be read here may stand still, so other agents may stay stopped too\n"
        ),
        "two stops' undos, given as one as a typed resume gives them: a machine \
         with one step that waits on its stop's record waits on it for all its \
         steps, and another stop's step beside it isn't tried either, as no look \
         undoes while that record is unread or reads as standing, so none is said \
         tried each minute, and what the undo itself couldn't read names no file"
    );
}

#[test]
fn a_resume_of_a_stop_another_machine_gave_says_the_starts_it_doesnt_let_go() {
    let ids = ["stop-all-1".to_owned()];
    let refused = ["stop-all-1 (in work)".to_owned()];
    assert_eq!(
        line(&Typed {
            refused: &refused,
            ..typed(&ids, &[], &[])
        }),
        "resumed stop-all-1; agents' starts refused here by stop-all-1 (in work) aren't \
         let go by this resume, only by one where the stop was said or by mycelium \
         starts resume, with --realm for a realm named; other agents carry on within \
         a minute\n",
        "the starts a given stop's script refused here are said left, and only other \
         agents to carry on"
    );
}

#[test]
fn a_typed_resumes_line_makes_plain_what_a_stop_names() {
    let ids = ["stop\u{1b}]52;c;eA==\u{7}-1\r\u{1b}[2K".to_owned()];
    let left = ["mac\nagents carry on\u{202e} not yet resumed".to_owned()];
    let refused = ["stop-all-1 (in wo\u{1b}[2Krk\n)".to_owned()];
    let moves = |said: &str| {
        !said.ends_with('\n')
            || said
                .trim_end_matches('\n')
                .contains(|one: char| one.is_control() || one == '\u{202e}')
    };
    let said = line(&typed(&ids, &[], &left));
    let stood = line(&Typed {
        stands: Some("slack\u{1b}[2K\n-C1-2.0"),
        refused: &refused,
        ..typed(&ids, &[], &[])
    });
    assert!(
        !moves(&said)
            && !moves(&stood)
            && said.contains("; still mac agents carry on  not yet resumed, tried")
            && stood.contains("by stop-all-1 (in wo [2Krk ) aren't let go")
            && stood.contains("; slack [2K -C1-2.0 still stands, so"),
        "an id and what is left, the stop that stands and a realm a mark names, \
         which whoever said the stop, named a machine or wrote a file's name chose, \
         reach Joel's terminal on one line with nothing that moves it, their words \
         kept: {said:?} {stood:?}"
    );
    // A list of what is left is no one name: it is said whole.
    let units: Vec<String> = (0..40).map(|at| format!("work-{at}.scope")).collect();
    let long = [format!("{} frozen", units.join(", "))];
    assert!(
        long[0].len() > 400 && line(&typed(&ids, &[], &long)).contains(long[0].as_str()),
        "a long list of units left is said whole, none cut out of its middle"
    );
    // An id is one name, however long whoever said the stop made
    // it: the one resumed and the one that stands are kept short.
    let named = ["stop-".repeat(100)];
    let short = line(&Typed {
        stands: Some(named[0].as_str()),
        ..typed(&named, &[], &[])
    });
    assert!(
        short.matches(" ... ").count() == 2 && !short.contains(named[0].as_str()),
        "a long id is told by its start and its end, where it is resumed and \
         where it stands: {short:?}"
    );
}

#[test]
fn what_cant_be_read_beside_a_resume_is_a_stop_that_may_stand_unseen() {
    let state = state("beside");
    let stops = state.join("stops");
    for (file, shadow) in [("a.json", false), ("a2.json", true)] {
        let record = json!({"id": file, "shadow": shadow, "reaches": ["realm:work"],
            "resumed": null});
        fs::write(stops.join(file), record.to_string()).expect("a record is written");
    }
    fs::create_dir_all(stops.join("folder.json")).expect("a folder in a record's place");
    fs::create_dir_all(stops.join("zz.json")).expect("another, later by name");
    let folder = stops.join("folder.json");
    let unread = format!("{}: Is a directory (os error 21)", folder.display());
    assert_eq!(
        after(&state),
        (None, beside(1, Some(&unread))),
        "one on less in shadow holds nothing and isn't counted, and what is in a \
         record's place and can't be read is a stop that may stand unseen, the \
         first of them by name named by its path with why"
    );
    assert_eq!(
        after(&state.join("none")),
        (None, Beside::default()),
        "where there is no stops' folder, none stands and none went unread"
    );
    // A state that is a file: its stops' folder is there to no one.
    let unlisted = stops.join("a.json/stops");
    let unread = format!("{}: Not a directory (os error 20)", unlisted.display());
    assert_eq!(
        after(&stops.join("a.json")),
        (None, beside(0, Some(&unread))),
        "where the stops' folder can't be listed, and not for want of one, a stop \
         may stand unseen, and the folder is what is named"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_not_yet_undone_that_went_unread_holds_back_what_is_left_which_is_said() {
    let state = state("held-back");
    fs::create_dir_all(state.join("paused")).expect("a folder of pauses");
    let pause = |undone: serde_json::Value| {
        let paused = json!({"id": "stop-all-1", "undone": undone});
        fs::write(state.join("paused/stop-all-1.json"), paused.to_string())
            .expect("a pause is written");
    };
    let record = state.join("stops/stop-all-1.json");
    fs::create_dir_all(&record).expect("a folder in its stop's record's place");
    pause(json!(null));
    let (_, waits) = after(&state);
    pause(json!(5));
    let (_, undone) = after(&state);
    let unread = format!("{}: Is a directory (os error 21)", record.display());
    assert_eq!(
        (waits.clone(), undone),
        (
            Beside {
                held: true,
                ..beside(0, Some(&unread))
            },
            beside(0, Some(&unread)),
        ),
        "a stop kept paused here and not yet undone, its record unread, holds every \
         undo back as a look weighs it; one undone holds none back"
    );
    let ids = ["stop-all-9".to_owned()];
    let stuck = [took("here", &["couldn't thaw work-1.scope: refused"])];
    let left = ["work-1.scope frozen".to_owned()];
    let said = [
        line(&Typed {
            beside: &waits,
            ..typed(&ids, &stuck, &[])
        }),
        line(&Typed {
            beside: &waits,
            ..typed(&ids, &[], &left)
        }),
        line(&Typed {
            beside: &waits,
            unplanned: Some("no plan"),
            ..typed(&ids, &[], &left)
        }),
    ];
    let back = "and no look tries again while a stop's record here is unread or reads as standing";
    let may = format!(
        "; a stop that couldn't be read here may stand still ({unread}), so agents may \
         stay stopped\n"
    );
    assert_eq!(
        said,
        [
            format!(
                "resumed stop-all-9; resuming every session on here; here couldn't thaw \
                 work-1.scope: refused, {back}{may}"
            ),
            format!("resumed stop-all-9; still work-1.scope frozen, {back}{may}"),
            format!(
                "resumed stop-all-9; still work-1.scope frozen, left to the daemon where \
                 it read a plan, as none could be read here (no plan), {back}{may}"
            ),
        ],
        "what an undo left, or a pause resumed elsewhere still holds, isn't said \
         tried each minute while a look undoes nothing, with or without a plan read"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_stands_by_its_record_whoever_said_it() {
    let state = state("everything");
    let stops = state.join("stops");
    let keep = |file: &str, record: serde_json::Value| {
        fs::write(stops.join(file), record.to_string()).expect("a record is written");
    };
    keep(
        "a.json",
        json!({"id": "scoped", "shadow": false, "reaches": ["realm:work"], "resumed": null}),
    );
    keep(
        "b.json",
        json!({"id": "shadowed", "shadow": true, "reaches": ["everything"],
            "resumed": null}),
    );
    keep(
        "c.json",
        json!({"id": "ended", "shadow": false, "reaches": ["everything"],
            "resumed": {"at": 1, "by": "joel"}}),
    );
    keep(
        "c1.json",
        json!({"id": "ended-less", "shadow": false, "reaches": ["realm:home"],
            "resumed": {"at": 1, "by": "joel"}}),
    );
    assert_eq!(
        after(&state),
        (None, beside(1, None)),
        "a stop on less than everything, one in shadow and one resumed hold no \
         agent on every reach, and only the live one on less that stands is \
         counted beside, not one resumed"
    );
    keep(
        "c2.json",
        json!({"id": "unsaid", "reaches": ["everything"], "resumed": null}),
    );
    assert_eq!(
        after(&state),
        (None, beside(1, None)),
        "nor does one whose record doesn't say it is live, read as in shadow, \
         which isn't counted either"
    );
    keep(
        "d.json",
        json!({"id": "slack-C1-2.0", "shadow": false,
            "reaches": ["pr:example/shop#12", "everything"], "resumed": null}),
    );
    assert_eq!(
        after(&state),
        (Some("slack-C1-2.0".to_owned()), beside(1, None)),
        "a live stop whose record reaches everything stands, though it has no \
         pause on this machine, and it isn't counted among those on less that \
         stand beside"
    );
    // Joel's own, with its pause here, is named ahead of it, though
    // its record is listed after.
    keep(
        "stop-all-9.json",
        json!({"id": "stop-all-9", "shadow": false, "reaches": ["everything"],
            "resumed": null}),
    );
    fs::create_dir_all(state.join("paused")).expect("a folder of pauses");
    fs::write(
        state.join("paused/stop-all-9.json"),
        json!({"id": "stop-all-9", "undone": null}).to_string(),
    )
    .expect("a pause is written");
    assert_eq!(
        after(&state).0.as_deref(),
        Some("stop-all-9"),
        "Joel's own stop on everything, paused here, is the one named where both \
         stand"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn the_starts_a_given_stop_refused_here_are_read_from_its_marks() {
    let state = state("marks");
    let stops = state.join("stops");
    for mark in [
        "stop-all-1.json",
        "stop-all-1.stopped",
        "stop-all-1.stopped-home",
        "stop-all-1.stopped-work",
        "stop-all-1.resumed-work",
        "stop-all-1.starts-kept-lab",
        "stop-all-1.stoppedness",
        // Another stop's record and marks, its id going on from a
        // mark of this one's, and one whose record is being written.
        "stop-all-1.stopped-lab.json",
        "stop-all-1.stopped-lab.realms-noted",
        "stop-all-1.stopped-lab.stopped",
        "stop-all-1.stopped-lab.stopped-work",
        "stop-all-1.stopped-den.new",
        "stop-all-1.stopped-den.realms-noted",
        "stop-all-1.stopped-lab.x",
        // Names no realm is written under.
        "stop-all-1.stopped-home lab",
        "stop-all-1.stopped-home_lab",
        // Realms named near what is left out, and by nothing.
        "stop-all-1.stopped-home.lab",
        "stop-all-1.stopped-lab",
        "stop-all-1.stopped-labs",
        "stop-all-1.stopped-new",
        "stop-all-1.stopped-",
        "stop-all-4.stopped-",
        "stop-all-4.resumed",
        "stop-all-10.stopped",
        "stop-all-2.stopped",
        "stop-all-2.resumed",
    ] {
        fs::write(stops.join(mark), "").expect("a mark is written");
    }
    let resumed = ["stop-all-1", "stop-all-2", "stop-all-3", "stop-all-4"].map(str::to_owned);
    assert_eq!(
        refused_here(&stops, &resumed),
        [
            "stop-all-1",
            "stop-all-1 (in home)",
            "stop-all-1 (in home.lab)",
            "stop-all-1 (in lab)",
            "stop-all-1 (in labs)",
            "stop-all-1 (in new)",
            "stop-all-4"
        ],
        "a stop is named for each realm its script refused starts in and no resume \
         has let go: not one let go since, one whose starts were refused before it, \
         another stop's, or one with no marks; nor is a name a mark that is another \
         stop's record or goes on from one past a dot, or holds what no realm's name \
         as a file's does, while a realm named near any of those is still read, the \
         one that stop's id is made of too, and a realm named by nothing reads as \
         mycelium's own, said once, which the bare mark's resume doesn't let go"
    );
    assert_eq!(
        refused_here(&stops, &["stop-all-1.stopped-lab".to_owned()]),
        ["stop-all-1.stopped-lab", "stop-all-1.stopped-lab (in work)"],
        "and the stop whose id goes on from that mark is read by its own"
    );
    assert!(
        refused_here(&stops.join("none"), &resumed).is_empty(),
        "where the stops' folder can't be listed, nothing is said refused"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn only_a_pause_whose_own_stop_went_unread_holds_undos_back_and_is_what_is_named() {
    let state = state("held-own");
    let stops = state.join("stops");
    fs::create_dir_all(state.join("paused")).expect("a folder of pauses");
    let pause = |id: &str| {
        let paused = json!({"id": id, "undone": null});
        fs::write(state.join(format!("paused/{id}.json")), paused.to_string())
            .expect("a pause is written");
    };
    // Another's record unread, first by name, beside a pause whose own
    // stop reads as resumed, as a look's undo that couldn't thaw leaves.
    let other = stops.join("folder.json");
    fs::create_dir_all(&other).expect("a folder in a record's place");
    let resumed = json!({"id": "stop-all-2", "shadow": false, "reaches": ["everything"],
        "resumed": {"at": 5, "by": "joel"}});
    fs::write(stops.join("stop-all-2.json"), resumed.to_string()).expect("a record is written");
    pause("stop-all-2");
    let first = format!("{}: Is a directory (os error 21)", other.display());
    assert_eq!(
        after(&state),
        (None, beside(0, Some(&first))),
        "a pause not yet undone whose own stop's record was read holds no undo back, \
         whatever else went unread: a look tries what is left each minute"
    );
    // Its own unread too, later by name than the other's.
    let own = stops.join("stop-all-3.json");
    fs::create_dir_all(&own).expect("a folder in its stop's record's place");
    pause("stop-all-3");
    let holds = Beside {
        held: true,
        ..beside(
            0,
            Some(&format!("{}: Is a directory (os error 21)", own.display())),
        )
    };
    assert_eq!(
        after(&state),
        (None, holds.clone()),
        "one whose own went unread holds them back, and its record is what is named, \
         ahead of one unread that is first by name and holds nothing"
    );
    let stuck = [took("here", &["couldn't thaw work-1.scope: refused"])];
    let under = line(&Typed {
        stands: Some("stop-all-9"),
        beside: &holds,
        ..typed(&[], &stuck, &[])
    });
    assert!(
        under.starts_with(
            "thawing every session on here; here couldn't thaw work-1.scope: refused; "
        ),
        "under a stop on everything that stands a step is said bare, held back or \
         not: {under:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_pause_whose_stops_folder_wont_list_is_held_back_and_the_folder_is_what_is_named() {
    // A stops' folder that can't be listed: a file in its place.
    let state = state("held-folder");
    fs::remove_dir_all(state.join("stops")).expect("the stops' folder taken away");
    fs::write(state.join("stops"), "").expect("a file in the folder's place");
    fs::create_dir_all(state.join("paused")).expect("a folder of pauses");
    let paused = json!({"id": "stop-all-1", "undone": null});
    fs::write(state.join("paused/stop-all-1.json"), paused.to_string()).expect("a pause");
    let folder = format!(
        "{}: Not a directory (os error 20)",
        state.join("stops").display()
    );
    assert_eq!(
        after(&state),
        (
            None,
            Beside {
                held: true,
                ..beside(0, Some(&folder))
            }
        ),
        "a pause not yet undone whose stop's folder wouldn't list is held back too, \
         the folder what is named"
    );
    let _ = fs::remove_dir_all(&state);
}
