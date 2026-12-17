//! The parts of a carried session's scratch, sent by the bulk road
//! once the session is started where it goes.
//!
//! A scratch past one archive is packed in parts its done file
//! names, and nothing of the share carries them: the carry asks its
//! machine's node to send them, once the machine carried to holds
//! the done file that names them, and waits for none. The node sends
//! by itself and the session is started ahead of its parts, so
//! nothing of them fails a carry: once the sessions run, one look
//! says how many have landed, and a send the node refused is said
//! with where the parts stay.

use super::*;

/// What the realm's node holds of its sessions' scratch parts, and
/// each send a carry asked of it.
#[derive(Default)]
pub(super) struct Parts {
    /// The sessions, by id, whose done file names parts, each with
    /// what a look finds of them once their send was asked.
    pub(super) named: Vec<(String, Vec<BulkPart>)>,
    /// Why the node takes no send, where it takes none.
    pub(super) untaken: Option<String>,
    /// Each send asked, by session, and whether the machine carried
    /// to held every done file by then.
    pub(super) asked: Vec<(String, bool)>,
    /// How many looks were made at how a send's parts fare.
    pub(super) looks: usize,
    /// Why a look can't tell how a send's parts fare, where it
    /// can't.
    pub(super) untold: Option<String>,
}

impl Parts {
    /// The parts the done file of `session` names, as a look finds
    /// them.
    fn of(&self, session: &str) -> &[BulkPart] {
        let found = self.named.iter().find(|(named, _)| named == session);
        found.map_or(&[], |(_, parts)| parts)
    }

    /// How many parts the done file of `session` names.
    pub(super) fn named(&self, session: &str) -> usize {
        self.of(session).len()
    }

    /// Takes the send of `session`, asked while the machine carried
    /// to `held` every done file or didn't, as a node does.
    pub(super) fn send(&mut self, session: &str, held: bool) -> Result<usize, String> {
        self.asked.push((session.to_owned(), held));
        self.untaken.clone().map_or(Ok(self.named(session)), Err)
    }

    /// What a look finds of the parts of `session`, where its send
    /// was asked.
    pub(super) fn fared(&mut self, session: &str) -> Result<Vec<BulkPart>, String> {
        self.looks += 1;
        if let Some(why) = &self.untold {
            return Err(why.clone());
        }
        if self.asked.iter().any(|(asked, _)| asked == session) {
            Ok(self.of(session).to_vec())
        } else {
            Err(format!("skiff's node holds no send of {session} to tern"))
        }
    }
}

/// Part `number` of the scratch of NAPS02, of 300 bytes, `sent` of
/// them sent: landed where every byte was.
fn part(number: u8, sent: u64) -> BulkPart {
    BulkPart {
        file: format!("s-naps02.scratch.{number}.tar"),
        bytes: 300,
        sent,
        landed: (sent == 300).then(|| "9f2c".to_owned()),
        refused: None,
    }
}

/// The realm where the done file of NAPS02 names two parts, of
/// which a look after their send finds `sent` bytes sent, each.
fn with_parts(sent: [u64; 2]) -> Realm {
    let parts = vec![part(1, sent[0]), part(2, sent[1])];
    Realm {
        parts: Parts {
            named: vec![("s-naps02".to_owned(), parts)],
            ..Parts::default()
        },
        ..realm()
    }
}

#[test]
fn a_session_whose_done_file_names_parts_has_them_sent_once_it_is_held_where_it_goes() {
    let mut realm = Realm {
        far: Far::StartedFirst,
        done_owed: vec![vec!["s-naps02".to_owned()], Vec::new()],
        ..with_parts([300, 300])
    };
    let (done, lines) = carried(&mut realm, "tern");
    assert!(done.is_ok(), "carried: {lines:?}");
    assert_eq!(
        realm.parts.asked,
        [("s-naps02".to_owned(), true)],
        "the one send, of the session that names parts, once tern held its done file: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        "3 sessions running on tern; the 2 parts of NAPS02's scratch landed on tern",
        "the answer says the scratch landed whole"
    );
}

#[test]
fn a_scratch_of_one_part_is_said_as_one_part() {
    let mut realm = with_parts([300, 300]);
    realm.parts.named[0].1.truncate(1);
    let (done, lines) = carried(&mut realm, "tern");
    assert!(done.is_ok(), "carried: {lines:?}");
    assert_eq!(
        last_said(&lines),
        "3 sessions running on tern; the 1 part of NAPS02's scratch landed on tern",
        "the count agrees at one"
    );
}

#[test]
fn a_carry_waits_for_no_part_and_says_how_many_landed_once_its_sessions_run() {
    let mut realm = with_parts([300, 100]);
    let (done, lines) = carried(&mut realm, "tern");
    assert!(done.is_ok(), "a move that put its session there: {lines:?}");
    assert_eq!(
        realm.parts.looks, 1,
        "one look at how the parts fare, and no wait on them: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        "3 sessions running on tern; 1 of the 2 parts of NAPS02's scratch landed on tern, and \
         skiff's node goes on sending the rest",
        "the answer says what had landed and that its node goes on"
    );
    assert_eq!(
        realm.afreshes, 1,
        "the one wait for the starts, none begun for the parts"
    );
}

#[test]
fn a_part_refused_fails_nothing_and_is_said_with_where_it_stays() {
    let mut realm = with_parts([300, 0]);
    let refused = "tern takes no part of s-naps02: its disk is past 70 hundredths full";
    realm.parts.named[0].1[1].refused = Some(refused.to_owned());
    let (done, lines) = carried(&mut realm, "tern");
    assert!(done.is_ok(), "a move that put its session there: {lines:?}");
    let unlanded = format!(
        "1 of the 2 parts of NAPS02's scratch landed on tern, and the rest stays on skiff: \
         {refused:?}"
    );
    assert_eq!(
        last_said(&lines),
        format!("3 sessions running on tern; {unlanded}"),
        "the answer says what never landed, in the node's words"
    );
    assert_eq!(realm.noted, [unlanded], "and the log says it too");
}

#[test]
fn a_send_the_node_takes_none_of_fails_nothing_and_is_said() {
    let mut realm = with_parts([0, 0]);
    let untaken = "skiff sends no part of s-naps02 to tern: skiff's node shares no hyphae";
    realm.parts.untaken = Some(untaken.to_owned());
    let (done, lines) = carried(&mut realm, "tern");
    assert!(done.is_ok(), "a move that put its session there: {lines:?}");
    let unsent = format!(
        "the parts of NAPS02's scratch weren't sent to tern and stay on skiff: {untaken:?}"
    );
    assert_eq!(
        last_said(&lines),
        format!("3 sessions running on tern; {unsent}"),
        "the answer says they stay, in the node's words"
    );
    assert_eq!(realm.noted, [unsent], "and the log says it too");
    assert_eq!(realm.parts.looks, 0, "no send was taken to look at");
}

#[test]
fn a_look_that_cant_tell_how_the_parts_fare_fails_nothing_and_is_said() {
    let mut realm = with_parts([300, 300]);
    let untold = "skiff's node didn't answer: it is starting again";
    realm.parts.untold = Some(untold.to_owned());
    let (done, lines) = carried(&mut realm, "tern");
    assert!(done.is_ok(), "a move that put its session there: {lines:?}");
    let unknown = format!("how the parts of NAPS02's scratch fare can't be told: {untold:?}");
    assert_eq!(
        last_said(&lines),
        format!("3 sessions running on tern; {unknown}"),
        "the answer says the send was taken and its parts unseen"
    );
    assert_eq!(realm.noted, [unknown], "and the log says it too");
}

#[test]
fn parts_whose_done_file_is_never_held_where_it_goes_are_not_sent() {
    let mut realm = Realm {
        far: Far::StartedFirst,
        done_owed: vec![vec!["s-naps02".to_owned()]],
        ..with_parts([0, 0])
    };
    let (done, lines) = carried(&mut realm, "tern");
    assert!(
        realm.parts.asked.is_empty(),
        "a part is taken only where a done file held there names it: {done:?} {lines:?}"
    );
    assert_eq!(
        realm.noted,
        [
            "the parts of NAPS02's scratch weren't sent to tern and stay on skiff: tern never \
          said it holds the done file that names them"
        ],
        "and the log says why none was sent, whatever the starts came to: {done:?} {lines:?}"
    );
}
