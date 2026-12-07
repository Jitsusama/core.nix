//! What the fake machine's mycelium answers, by the realm it is asked
//! in: most as a node that takes each act, and a few named for how
//! theirs doesn't, which the cases join to see what a stop makes of it.

use super::Machine;

/// What the realm `wordy` answers a stop of its starts and a list of its
/// sessions: a refusal whose words run past what is told of an answer.
const WORDY: &str = concat!(
    r#"{"Err":"the starts' stop couldn't be changed: /home/joel/.local/state/"#,
    r#"mycelium/wordy/starts.stopped: Read-only file system (os error 30)"}"#,
);

/// As mycelium's node answers an act on starts: how they then stand.
fn starts_stand(stopped: bool) -> String {
    format!(r#"{{"Ok":{{"Starts":{{"stopped":{stopped},"newest":[]}}}}}}"#)
}

/// What `machine`'s mycelium prints when asked `words`, nothing for words
/// it doesn't know.
pub(super) fn answers(machine: &mut Machine, words: &[&str]) -> String {
    match words {
        // mycelium's client prints the node's refusal and still ends 0.
        ["sessions", "--realm", "refuses"] => {
            r#"{"Err":"who asks couldn't be told: gone"}"#.to_owned()
        }
        ["sessions", "--realm", "bare"] => r#"{"Ok":"Done"}"#.to_owned(),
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
        // than asked, or says nothing of them.
        ["starts", "stop", "--realm", "open"] => starts_stand(false),
        ["starts", "resume", "--realm", "held"] => starts_stand(true),
        ["starts", "stop" | "resume", "--realm", "done"] => r#"{"Ok":"Done"}"#.to_owned(),
        // A node whose hold lands before it fails to answer with it.
        ["starts", "stop", "--realm", "lands"] => {
            machine.landed = true;
            r#"{"Err":"the newest starts couldn't be read"}"#.to_owned()
        }
        ["starts", "resume", "--realm", "lands"] => {
            machine.landed = false;
            starts_stand(false)
        }
        ["starts", "list", "--realm", "lands"] => starts_stand(machine.landed),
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
        // The node answers each act with how the starts now stand.
        ["starts", act @ ("list" | "stop" | "resume"), ..] => starts_stand(if *act == "list" {
            machine.starts_stopped
        } else {
            *act == "stop"
        }),
        _ => String::new(),
    }
}
