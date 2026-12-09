//! The one line a resume Joel typed ends on: what it resumed, what its
//! undo left and why, and whether agents carry on. They do within a
//! minute only where nothing holds them still. A stop on everything
//! that stands after the resume holds every agent, whether Joel said
//! it here, it was said in Slack or widened, or another machine gave
//! it. A step the undo couldn't take holds what it names, but for the
//! one that only couldn't write down what was undone. And a stop that
//! another machine gave this one leaves refused the starts its script
//! refused here, which no resume typed here lets go. So the line says
//! of each no more than is so.

use std::fs;
use std::path::Path;

use super::words::{and, one_line, plain};
use super::{Took, file_of, said, undoing};
use crate::resume;

/// What a resume Joel typed came to, as [`line`] says it.
pub struct Typed<'a> {
    /// The stops it marked resumed, by id.
    pub resumed: &'a [String],
    /// How each machine took the undo; none where nothing was undone.
    pub undone: &'a [Took],
    /// What stops resumed still hold, read where nothing was undone
    /// ([`left`](super::left)).
    pub left: &'a [String],
    /// Whether the plan to undo by was read. Where it wasn't, no undo
    /// was taken here, and only the daemon tries what is left, where
    /// it read a plan of its own.
    pub planned: bool,
    /// The stops among those resumed whose script refused agents'
    /// starts here for another machine ([`refused_here`]).
    pub refused: &'a [String],
    /// The stop on everything that stands after it, by id, if one does
    /// ([`stop_on_everything`]).
    pub stands: Option<&'a str>,
    /// Why the resume itself couldn't be kept, where it couldn't.
    pub unkept: Option<&'a str>,
}

/// The line, ended. Where a stop on everything stands still, agents
/// are said to stay stopped at least until that stop is resumed too,
/// since it is one of however many stand, and what
/// an undo left or couldn't take is said bare: under Joel's own no
/// undo is tried while it stands, under another's one is, and the
/// line says neither. An undo taken under one is said to thaw, since
/// its sessions stay parked. Otherwise what is left is tried again
/// each minute, by the daemon alone where no plan was read here, and
/// only the agents nothing was left of are said to carry on. What a
/// stop names came from whoever said it, so each id and each thing
/// left is made plain, as the machines [`said`] names are. An id is
/// kept short as theirs are; a thing left is a whole list, of units
/// or of machines, so it is said whole, as it was before it was made
/// plain. Starts a given stop refused in a realm are let go by hand
/// with that realm named, as its script names it (src/pause/stop.sh);
/// the line names the realm as its mark does, a file's name.
#[must_use]
pub fn line(typed: &Typed) -> String {
    let short = |names: &[String]| -> Vec<String> {
        names.iter().map(|name| one_line(name, " ")).collect()
    };
    let whole =
        |lists: &[String]| -> Vec<String> { lists.iter().map(|list| plain(list, " ")).collect() };
    let resumed = short(typed.resumed).join(", ");
    let unkept = typed
        .unkept
        .map_or_else(String::new, |why| format!("; {why}"));
    let (act, tried) = match (typed.stands, typed.planned) {
        (Some(_), _) => ("thawing", ""),
        (None, true) => ("resuming", ", tried again each minute"),
        (None, false) => (
            "resuming",
            ", left to the daemon, as no plan could be read here",
        ),
    };
    let body = if !typed.undone.is_empty() && typed.resumed.is_empty() {
        said(act, typed.undone, None)
    } else if !typed.undone.is_empty() {
        format!("resumed {resumed}; {}", said(act, typed.undone, None))
    } else if typed.left.is_empty() {
        format!("resumed {resumed}")
    } else {
        format!(
            "resumed {resumed}; still {}{tried}",
            whole(typed.left).join(", ")
        )
    };
    let refused = if typed.refused.is_empty() {
        String::new()
    } else {
        let stops: Vec<&str> = typed.refused.iter().map(String::as_str).collect();
        format!(
            "; agents' starts refused here by {} aren't let go by this resume, only by one \
             where the stop was said or by mycelium starts resume, with --realm for a \
             realm named",
            and(&stops)
        )
    };
    let holds = |one: &Took| one.failed.iter().any(|step| !undoing::only_unwritten(step));
    let some_left =
        !typed.left.is_empty() || !typed.refused.is_empty() || typed.undone.iter().any(holds);
    let close = match typed.stands {
        Some(id) => format!(
            "{} still stands, so agents stay stopped at least until it is resumed too",
            one_line(id, " ")
        ),
        None if some_left => "other agents carry on within a minute".to_owned(),
        None => "agents carry on within a minute".to_owned(),
    };
    format!("{body}{refused}{unkept}; {close}\n")
}

/// The stop on everything that stands under `state`, by id, if one
/// does: Joel's own with its pause here ([`stands`](super::stands)),
/// and else any live stop whose record reaches everything, as one
/// said in Slack, one widened, or one another machine gave this one,
/// which parks every session as his does. One in shadow holds nothing,
/// and one whose record can't be read isn't seen.
#[must_use]
pub fn stop_on_everything(state: &Path) -> Option<String> {
    super::stands(state).or_else(|| {
        resume::standing(&state.join("stops"))
            .into_iter()
            .find(|stop| {
                stop.record["shadow"] == false
                    && resume::reaches(&stop.record).contains(&"everything")
            })
            .map(|stop| stop.id)
    })
}

/// The stops among `resumed` whose script refused agents' starts on
/// this machine when another gave it the stop, and that no resume
/// asked from there has let go since, as the marks beside each record
/// in `stops` say (src/pause/stop.sh): each by its id, with the realm
/// its mark names, as a file's, where it names one. A resume typed
/// here lets none of them go, and whether Joel has by hand isn't
/// known here, so the line says only what this resume doesn't do.
/// The script writes its mark before it asks, so a stop may be named
/// whose ask the node then failed, which errs toward saying held.
/// Where the folder can't be listed, or a name in it can't be read,
/// no mark is seen there and nothing is said refused by it, as a
/// record that can't be read isn't seen.
#[must_use]
pub fn refused_here(stops: &Path, resumed: &[String]) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(stops)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .collect();
    names.sort();
    let mut refused = Vec::new();
    for id in resumed {
        let file = file_of(id);
        let stopped = format!("{file}.stopped");
        for mark in names.iter().filter_map(|name| name.strip_prefix(&stopped)) {
            // A realm's mark is a dash and its name; mycelium's own is
            // bare. Anything else is no mark of this stop's.
            let realm = match mark.strip_prefix('-') {
                Some(realm) => Some(realm),
                None if mark.is_empty() => None,
                None => continue,
            };
            if names.contains(&format!("{file}.resumed{mark}")) {
                continue;
            }
            refused.push(realm.map_or_else(|| id.clone(), |realm| format!("{id} (in {realm})")));
        }
    }
    refused
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use serde_json::json;

    use super::{Took, Typed, line, refused_here, stop_on_everything};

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
            planned: true,
            refused: &[],
            stands: None,
            unkept: None,
        }
    }

    /// A state folder of its own for the case `name`, its stops' made.
    fn state(name: &str) -> PathBuf {
        let state =
            std::env::temp_dir().join(format!("pineapple-typed-{name}-{}", std::process::id()));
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
            planned: false,
            ..typed(&ids, &[], &left)
        };
        assert_eq!(
            (line(&typed(&ids, &stuck, &[])), line(&unkept)),
            (
                "resumed stop-all-1; resuming every session on here; here couldn't thaw \
                 work-1.scope: refused, tried again each minute; other agents carry on \
                 within a minute\n"
                    .to_owned(),
                "resumed stop-all-1; still work-1.scope frozen, left to the daemon, as no \
                 plan could be read here; couldn't keep the resume: no room; other agents \
                 carry on within a minute\n"
                    .to_owned(),
            ),
            "what a step left holds isn't said to carry on, whether this resume's undo \
             left it or no plan was read here to undo it by, which leaves it to the daemon"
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
                planned: false,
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
        assert_eq!(
            stop_on_everything(&state),
            None,
            "a stop on less than everything, one in shadow and one resumed hold no \
             agent on every reach"
        );
        keep(
            "c2.json",
            json!({"id": "unsaid", "reaches": ["everything"], "resumed": null}),
        );
        assert_eq!(
            stop_on_everything(&state),
            None,
            "nor does one whose record doesn't say it is live, read as in shadow"
        );
        keep(
            "d.json",
            json!({"id": "slack-C1-2.0", "shadow": false,
                "reaches": ["pr:example/shop#12", "everything"], "resumed": null}),
        );
        assert_eq!(
            stop_on_everything(&state).as_deref(),
            Some("slack-C1-2.0"),
            "a live stop whose record reaches everything stands, though it has no \
             pause on this machine"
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
            stop_on_everything(&state).as_deref(),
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
            "stop-all-10.stopped",
            "stop-all-2.stopped",
            "stop-all-2.resumed",
        ] {
            fs::write(stops.join(mark), "").expect("a mark is written");
        }
        let resumed = ["stop-all-1", "stop-all-2", "stop-all-3"].map(str::to_owned);
        assert_eq!(
            refused_here(&stops, &resumed),
            ["stop-all-1", "stop-all-1 (in home)"],
            "a stop is named for each realm its script refused starts in and no resume \
             has let go: not one let go since, one whose starts were refused before it, \
             another stop's, or one with no marks"
        );
        assert!(
            refused_here(&stops.join("none"), &resumed).is_empty(),
            "where the stops' folder can't be listed, nothing is said refused"
        );
        let _ = fs::remove_dir_all(&state);
    }
}
