//! What the fake machine's mycelium answers, by the realm it is asked
//! in: most as a node that takes each act, and a few named for how
//! theirs doesn't, which the cases join to see what a stop makes of it.
//! An act on the stops another machine's node keeps is answered by the
//! machine it names.

use serde_json::Value;

use super::Machine;

/// What a case sets as `unreached` to have the link to `room` down.
pub(super) const LINK_DOWN: &str = "the room's link";

/// What a case sets as `unreached` to have `room` keep what it is
/// handed and its answer lost on the way back.
pub(super) const ANSWER_LOST: &str = "the room's answer";

/// What [`Machine::unreached`] holds while no link reaches any machine
/// whose node is asked to keep a stop.
pub(super) const NO_LINKS: &str = "every link";

/// The fields a node keeps of a stop, and of when it was resumed
/// (mycelium's `src/stop_kept.rs` at 72485992), which needs none but
/// its id. Its client refuses a record holding any other before any
/// link is asked, ending 64, which pineapple reads as an act that
/// isn't for the machine and follows with a run: so the fake fails
/// the case that put such a record, whatever machine it names, where
/// an answer of 64 would pass unseen by each case that counts no run.
const KEPT: [&str; 8] = [
    "id", "shadow", "said_by", "where", "words", "reaches", "resumed", "sent",
];

/// The first field of `copy` no node keeps, where it holds one.
fn unkept(copy: &Value) -> Option<&String> {
    fn among<'a>(of: &'a Value, kept: &[&str]) -> Option<&'a String> {
        let mut fields = of.as_object()?.keys();
        fields.find(|field| !kept.contains(&field.as_str()))
    }
    among(copy, &KEPT).or_else(|| among(&copy["resumed"], &["at", "by"]))
}

/// What mycelium answers an act on the stops another machine's node
/// keeps, `asked` after `stops keep`, by the machine
/// named, as its client ends and what it says (mycelium's design of
/// the act): `room` keeps a stops folder of its node's, which keeps
/// each copy under its id and names where it came from, while its link
/// is up, and refuses one sent before the copy it holds of that id;
/// `full` holds as many as it may; `slow` didn't answer in time, so
/// whether it kept the copy isn't known; `away` has no link up; `bare` was
/// told no folder; and any other, as the Mac, is one of Joel's own that
/// this machine never made. A record holding a field no node keeps
/// fails its case. Words set any other way than a realm, a
/// `--`, the machine and one word more fail as nothing here reads, so
/// no case passes on them.
pub(super) fn stops(machine: &mut Machine, act: &str, asked: &[&str]) -> Result<String, String> {
    let ended = |said: &str, status: u8| Err(format!("mycelium: {said} (exit status: {status})"));
    let (["--", at, last] | ["--realm", _, "--", at, last]) = asked else {
        return ended(&format!("the fake can't read {asked:?}"), 1);
    };
    if act != "keep" {
        return ended(
            &format!("the fake takes no {act}, which nothing here asks"),
            1,
        );
    }
    let mut copy: Value = serde_json::from_str(last).expect("a record as JSON");
    let stray = unkept(&copy);
    assert!(
        stray.is_none(),
        "a node keeps no field {stray:?} of a stop, which {at} was asked to keep"
    );
    match *at {
        any if machine.unreached == Some(NO_LINKS) => {
            ended(&format!("unreached: no link reaches {any} now"), 69)
        }
        "room" if machine.unreached == Some(LINK_DOWN) => {
            ended("unreached: no link reaches room now", 69)
        }
        "room" => {
            let id = copy["id"].as_str().expect("a copy names its id").to_owned();
            let key = ("room".to_owned(), id);
            let held = machine
                .kept
                .get(&key)
                .and_then(|held| held["sent"].as_u64());
            if let (Some(held), Some(sent)) = (held, copy["sent"].as_u64())
                && held > sent
            {
                let later = format!("sent at {held}, later than this one's {sent}");
                return ended(
                    &format!("refused: the record of that id there was {later}"),
                    65,
                );
            }
            copy["carried_from"] = Value::from("here");
            machine.kept.insert(key, copy);
            if machine.unreached == Some(ANSWER_LOST) {
                return ended("unknown: room didn't answer within 30 s", 75);
            }
            Ok("kept\n".to_owned())
        }
        "full" => ended("refused: full holds 256 stops already", 65),
        "slow" => ended("unknown: slow didn't answer within 30 s", 75),
        "away" => ended("unreached: no link reaches away now", 69),
        "bare" => ended("no-folder: bare's node keeps no stops folder", 78),
        own => ended(
            &format!("not-its-maker: {own} takes no machine's word as its maker's"),
            77,
        ),
    }
}

/// What the realm `wordy` answers a stop of its starts and a list of its
/// sessions: a refusal whose words run past what is told of an answer,
/// as mycelium's node refuses an agent that asks from a unit long named.
const WORDY: &str = concat!(
    r#"{"Err":"this asks from app-pi-0123456789abcdef0123456789abcdef0.scope, "#,
    r#"an agent's, so it can't stop, resume or list agents' starts: "#,
    r#"only the person's own login does"}"#,
);

/// A stop of starts answered as mycelium's client prints it, read from
/// its source at 8d837676 rather than captured: the node's answer as one
/// compact line in the order its wire declares, `stopped` then `newest`,
/// with a start the node refused listed in it.
const AS_PRINTED: &str = concat!(
    r#"{"Ok":{"Starts":{"stopped":true,"newest":[{"at":1796600000000,"#,
    r#""by":{"Agent":"fence"},"started_by":"OX4WFV","folder":"/home/joel/src","#,
    r#""program":"pi","refused":"the person stopped agents starting sessions"}]}}}"#,
);

/// How an answer to a stop of agents' starts is read: they stand refused,
/// so the stop took; it doesn't say, so the hold is told as failed and
/// kept to be let go; or the node refused, so there is none to let go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Read {
    Stand,
    Untold,
    Refused,
}

/// Answers mycelium may print to a stop of agents' starts, each by name
/// with how this machine reads it and how the script another machine
/// runs does, so one answer is given to both readings and a row where
/// they part says so. As a list of starts, each reads as already refused
/// where it reads here or there as standing, and otherwise as open or as
/// not saying, which [`MIDDLE_OPEN`] is read as by turns.
pub(super) const READ: &[(&str, &str, Read, Read)] = &[
    ("printed", AS_PRINTED, Read::Stand, Read::Stand),
    (
        "spaced",
        r#"{"Ok": {"Starts": {"stopped": true, "newest": []}}}"#,
        Read::Stand,
        Read::Stand,
    ),
    (
        "pretty",
        "{\n\t\"Ok\": {\r\n\t\t\"Starts\": {\n\t\t\t\"stopped\": true,\n\
         \t\t\t\"newest\": []\n\t\t}\n\t}\n}",
        Read::Stand,
        Read::Stand,
    ),
    (
        "last",
        r#"{"Ok":{"Starts":{"newest":[{"at":1,"stopped":false}],"stopped":true}}}"#,
        Read::Stand,
        Read::Stand,
    ),
    (
        "alone",
        r#"{"Ok":{"Starts":{"stopped":true}}}"#,
        Read::Stand,
        Read::Stand,
    ),
    // Between two other things `stopped` is read here and not there,
    // where sh can't tell it from one of a start listed beside it.
    (
        "middle",
        r#"{"Ok":{"Starts":{"at":1,"stopped":true,"newest":[]}}}"#,
        Read::Stand,
        Read::Untold,
    ),
    // So is one with anything beside `Ok`, or beside `Starts` in it,
    // since the script wants `Starts` to end the answer.
    (
        "beside-ok",
        r#"{"Ok":{"Starts":{"stopped":true,"newest":[]}},"id":7}"#,
        Read::Stand,
        Read::Untold,
    ),
    (
        "beside-starts",
        r#"{"Ok":{"Starts":{"stopped":true,"newest":[]},"at":1}}"#,
        Read::Stand,
        Read::Untold,
    ),
    // And the partings that read a hold there where none is said:
    // anything after `Starts`, in `Ok` or beside it, whose last object
    // ends with a `stopped`, which sh can't tell from the end of
    // `Starts`. mycelium prints `Starts` alone in its `Ok`, and nothing
    // after it, so it takes a wire that changed to meet either.
    (
        "after-starts",
        r#"{"Ok":{"Starts":{},"Other":{"at":1,"stopped":true}}}"#,
        Read::Untold,
        Read::Stand,
    ),
    (
        "after-ok",
        r#"{"Ok":{"Starts":{}},"Other":{"Deep":{"at":1,"stopped":true}}}"#,
        Read::Untold,
        Read::Stand,
    ),
    (
        "after-open",
        r#"{"Ok":{"Starts":{"stopped":false}},"Other":{"Deep":{"at":1,"stopped":true}}}"#,
        Read::Untold,
        Read::Stand,
    ),
    (
        "open",
        r#"{"Ok":{"Starts":{"stopped":false,"newest":[]}}}"#,
        Read::Untold,
        Read::Untold,
    ),
    // A start listed with a `stopped` of its own says nothing of how the
    // starts stand.
    (
        "nested",
        r#"{"Ok":{"Starts":{"newest":[{"at":1,"stopped":true}]}}}"#,
        Read::Untold,
        Read::Untold,
    ),
    (
        "nested-open",
        r#"{"Ok":{"Starts":{"stopped":false,"newest":[{"at":1,"stopped":true}]}}}"#,
        Read::Untold,
        Read::Untold,
    ),
    (
        "cut",
        r#"{"Ok":{"Starts":{"stopped":true,"newest":["#,
        Read::Untold,
        Read::Untold,
    ),
    ("done", r#"{"Ok":"Done"}"#, Read::Untold, Read::Untold),
    ("nothing", "", Read::Untold, Read::Untold),
    (
        "refused",
        r#"{"Err":"the starts' stop couldn't be changed: Read-only file system (os error 30)"}"#,
        Read::Refused,
        Read::Refused,
    ),
    (
        "refused-oddly",
        r#"{"Err":{"why":"odd"}}"#,
        Read::Refused,
        Read::Refused,
    ),
    (
        "refused-cut",
        r#"{"Err":"the starts' stop couldn't"#,
        Read::Untold,
        Read::Untold,
    ),
];

/// A list that says agents' starts stand open with `stopped` between two
/// other things: read as open here and as not saying there, so a hold
/// the node refuses after it has the list asked once more here and is
/// forgotten unasked there, each telling it its own way. Both forget the
/// hold, and mycelium doesn't print the shape.
pub(super) const MIDDLE_OPEN: &str = r#"{"Ok":{"Starts":{"at":1,"stopped":false,"newest":[]}}}"#;

impl Machine {
    /// What the realm `reads` answers the next ask of `act` on its
    /// starts, or any realm one of who runs `sessions`, or the realm
    /// NAME one of `sessions in NAME`, where the case said: each
    /// answer in turn, the last to every ask after.
    fn said(&mut self, act: &str) -> Option<String> {
        let answers = self.says.get_mut(act)?;
        if answers.len() > 1 {
            return Some(answers.remove(0));
        }
        answers.first().cloned()
    }
}

/// As mycelium's node answers an act on starts: how they then stand.
fn starts_stand(stopped: bool) -> String {
    format!(r#"{{"Ok":{{"Starts":{{"stopped":{stopped},"newest":[]}}}}}}"#)
}

/// What `machine`'s mycelium prints when asked `words`, nothing for words
/// it doesn't know.
pub(super) fn answers(machine: &mut Machine, words: &[&str]) -> String {
    if let ["starts", act, "--realm", "reads"] = words
        && let Some(said) = machine.said(act)
    {
        return said;
    }
    if let ["sessions", "--realm", realm] = words
        && let Some(said) = machine.said(&format!("sessions in {realm}"))
    {
        return said;
    }
    if let ["sessions", ..] = words
        && let Some(said) = machine.said("sessions")
    {
        return said;
    }
    match words {
        // mycelium's client prints the node's refusal and still ends 0.
        ["sessions", "--realm", "refuses"] => {
            r#"{"Err":"who asks couldn't be told: gone"}"#.to_owned()
        }
        ["starts", "stop" | "resume", "--realm", "refuses"]
        | ["starts", "resume", "--realm", "stuck"] => {
            r#"{"Err":"the starts' stop couldn't be changed: read-only"}"#.to_owned()
        }
        ["starts", "stop", "--realm", "odd"] => r#"{"Err":{"why":"odd"}}"#.to_owned(),
        ["starts", "stop", "--realm", "mute"] => String::new(),
        ["starts", "stop", "--realm", "wordy"] | ["sessions", "--realm", "wordy"] => {
            WORDY.to_owned()
        }
        // A node that takes the act and says the starts stand otherwise
        // than asked, or answers without what was asked for.
        ["starts", "stop", "--realm", "open"] => starts_stand(false),
        ["starts", "resume", "--realm", "held"] => starts_stand(true),
        ["sessions", "--realm", "bare"] | ["starts", "stop" | "resume", "--realm", "done"] => {
            r#"{"Ok":"Done"}"#.to_owned()
        }
        // A node whose hold lands before it fails to answer with it.
        ["starts", "stop", "--realm", "lands"] => {
            machine.held.insert("lands".to_owned());
            r#"{"Err":"the newest starts couldn't be read"}"#.to_owned()
        }
        // A node that refuses a hold until it takes one.
        ["starts", "stop", "--realm", "late"] if !machine.late_takes => {
            r#"{"Err":"the starts' stop couldn't be changed: read-only"}"#.to_owned()
        }
        ["sessions", "--realm", "personal"] => r#"{"Ok":{"Sessions":[
                {"id":"p1","machine":"builder","state":"idle"},
                {"id":"p2","machine":"here","state":"ended"}]}}"#
            .to_owned(),
        ["sessions", ..] => r#"{"Ok":{"Sessions":[
                {"id":"a","machine":"here","state":"busy"},
                {"id":"b","machine":"here","state":"idle"},
                {"id":"c","machine":"here","state":"ended"},
                {"id":"d","machine":"mac","state":"idle"}]}}"#
            .to_owned(),
        // The node answers each act with how the starts now stand, a hold
        // Joel placed before the stop standing whatever is asked.
        ["starts", act @ ("list" | "stop" | "resume"), realm @ ..] => {
            let realm = realm.last().copied().unwrap_or_default().to_owned();
            match *act {
                "stop" => machine.held.insert(realm.clone()),
                "resume" => machine.held.remove(&realm),
                _ => false,
            };
            starts_stand(machine.starts_stopped || machine.held.contains(&realm))
        }
        _ => String::new(),
    }
}
