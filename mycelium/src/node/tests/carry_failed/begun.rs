//! The node the cases of `../carry_failed.rs` begin on: skiff holding
//! each session of one carry it carries on, as they stand once told,
//! or once each carried and closed.

use super::*;

/// Skiff holding `sessions`, each an id and its address, whose one
/// carry to tern it carries on for `by`: a line kept of each, saying
/// `also` beside what a line says of its session, told unfenced, and
/// its handover made. None has left: each runs on skiff still and no
/// done file is written. What it answers as, the sessions as the
/// carry holds them, in the order given, and when the carry began.
pub(super) fn each_told<const N: usize>(
    dir: &Path,
    by: &str,
    sessions: [(&str, &str); N],
    also: &Value,
) -> (Shared<Memory>, [Session; N], jiff::Timestamp) {
    let on_skiff = sessions.map(|(id, address)| (id, address, "skiff"));
    let mut skiff = forking_skiff(dir, &on_skiff, By::Person);
    skiff.carries = dir.join("carries.jsonl");
    let scratch = dir.join("scratch");
    skiff.scratch = Some(scratch.clone());
    let began = jiff::Timestamp::now();
    for (id, address) in sessions {
        let mut carry = json!({"at": began.to_string(), "by": by, "session": id,
                               "address": address, "quest": QUEST, "from": "skiff",
                               "to": "tern", "why": "skiff is short of memory",
                               "fence": "none"});
        if let (Some(carry), Some(also)) = (carry.as_object_mut(), also.as_object()) {
            carry.extend(also.clone());
        }
        ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    }
    // As a node keeps it: its own account's alone to write, whatever
    // this run's mask would leave open.
    for (path, mode) in [(dir, 0o700), (skiff.carries.as_path(), 0o600)] {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("it is closed");
    }
    let held = sessions.map(|(id, _)| {
        (skiff.lock().state.sessions().into_iter())
            .find(|one| one.id == id)
            .expect("its session stands here as it is told")
    });
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    fs::create_dir_all(&handover).expect("its handover");
    (skiff, held, began)
}

/// As [`each_told`], each session having carried and closed since: its
/// done file written, and each ended on skiff, its presence saying
/// `stands`, and when, beside its session, its address and its fence,
/// or with none no time, so the node lists no session by that id.
pub(super) fn each_carried_on<const N: usize>(
    dir: &Path,
    by: &str,
    sessions: [(&str, &str); N],
    (also, stands): (&Value, Option<&Value>),
) -> (Shared<Memory>, [Session; N], jiff::Timestamp) {
    let (skiff, held, began) = each_told(dir, by, sessions, also);
    let scratch = skiff.scratch.as_ref().expect("it shares a scratch");
    let handover = through::handover(scratch, QUEST, &skiff.hostname);
    for (id, address) in sessions {
        let done = json!({"session": id, "at": jiff::Timestamp::now().to_string()});
        fs::write(handover.join(format!("{id}.done.json")), done.to_string()).expect("it left");
        let mut ended = json!({"session": id, "addresses": [address], "fence": "none"});
        if let (Some(ended), Some(stands)) =
            (ended.as_object_mut(), stands.and_then(Value::as_object))
        {
            ended.extend(stands.clone());
            ended.insert("at".to_owned(), json!(jiff::Timestamp::now().to_string()));
        }
        skiff.store.start_here(id, ended, false);
    }
    skiff.read_sessions();
    (skiff, held, began)
}
