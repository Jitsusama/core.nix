//! What this machine's node says of a carry that takes a join's
//! session away from the machine it is joined on ([`Carried`],
//! [`carried`]): which carry of several is the newest, where the
//! carries lead the session from there ([`led_from`]), and the
//! lines a window that waits on one says.

use std::path::Path;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _};

use super::ASKED_WITHIN;

/// What this machine's node says of a carry of one session away
/// from one machine.
pub(super) enum Carried {
    /// One takes it: the newest of the session's stands ordered,
    /// carrying or arrived, and is to another machine than the one
    /// asked of.
    Taken {
        /// Where the carries lead the session from the machine
        /// asked of, read beside the machine the node lists it on
        /// where one was given ([`led_from`]), none where they lead
        /// it nowhere from there.
        to: Option<String>,
        /// The account the system says what answered runs as, none
        /// where it says none.
        by: Option<u32>,
    },
    /// None does: there is none, or the newest failed, was refused,
    /// stands stuck or is to the machine asked of, as one that
    /// brought the session back is.
    Nowhere,
    /// The node didn't say: it answered nothing within
    /// [`ASKED_WITHIN`], or no records.
    Unheard,
}

impl Carried {
    /// Whether what answered, as `account`, says a carry takes the
    /// session and the carries lead it to the machine `to`. A window
    /// is moved at once only on this. That a carry takes the session
    /// says nothing of where the node lists it: the newest of the id
    /// from any machine was read, so a seat elsewhere that said the
    /// id and ordered a carry of its own made both the listing and
    /// the record (HBZALA's row of 10 December 2026). And what another
    /// account than the join's own says of the carries is no word of
    /// its node, as with the watch (our council 000136).
    pub(super) fn leads_to(&self, to: &str, account: u32) -> bool {
        matches!(self, Self::Taken { to: Some(led), by }
            if led == to && *by == Some(account))
    }
}

/// Whether a carry takes the session `id` away from the machine
/// `on`, as the node at `node` says of the carries it keeps and
/// those other machines' nodes told it of (the `carry` records of
/// its daemon interface), by the newest of that session from any
/// machine ([`taken_away`]), with where they lead it from `on`,
/// read beside `listed`, the machine the node lists the session
/// on, where the asker has one ([`led_from`]), and the account the
/// system says what answered runs as. A node that answers the ask with records, none
/// of them such a carry, has said there is none. One that can't be asked, answers
/// with no records, as one that refuses the ask does, or answers
/// nothing within [`ASKED_WITHIN`] has said nothing: a node that
/// fails at that one ask must not end a hold under a session a carry
/// is taking, and where the node is gone its watch ends too.
pub(super) async fn carried(node: &Path, id: &str, on: &str, listed: Option<&str>) -> Carried {
    const ASKS: &[u8] = b"{\"id\":0,\"ask\":\"hello\"}\n\
                          {\"id\":1,\"ask\":\"list\",\"kind\":\"carry\"}\n";
    let asked = async {
        let stream = tokio::net::UnixStream::connect(node).await.ok()?;
        let by = stream.peer_cred().ok().map(|far| far.uid());
        let (reading, mut writing) = stream.into_split();
        writing.write_all(ASKS).await.ok()?;
        let mut lines = tokio::io::BufReader::new(reading).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let Ok(answer) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if answer.get("id").and_then(Value::as_u64) == Some(1) {
                let records = answer.get("records").and_then(Value::as_array);
                return records.map(|records| (records.clone(), by));
            }
        }
        None
    };
    let Ok(Some((carries, by))) = tokio::time::timeout(ASKED_WITHIN, asked).await else {
        return Carried::Unheard;
    };
    if taken_away(&carries, id, on) {
        let to = led_from(&carries, id, on, listed).map(str::to_owned);
        Carried::Taken { to, by }
    } else {
        Carried::Nowhere
    }
}

/// When `carry` says it was ordered, read as a time: none where it
/// says none, or none that reads as a time, which counts as older
/// than any time. A node stamps to the part of a second it reads,
/// and read as letters two stamps in one second fall in no order
/// of time: «09:00:00.5Z» before «09:00:00Z» (KP0L6A and our
/// councils 000140 and 000142 of 10 December 2026).
fn ordered_at(carry: &Value) -> Option<jiff::Timestamp> {
    let at = carry.get("at").and_then(Value::as_str)?;
    at.parse().ok()
}

/// Where `carries` lead the session `id` from `on`, and none where
/// they lead it nowhere from there. They are read by what each
/// says it is from and to and by when it was ordered, never by how
/// the node says each stands: a node judges that from where it
/// sees the id run as it is asked, the very listing a window would
/// follow, so a carry's standing vouches for nothing the listing
/// doesn't say itself, and the first carry of a session carried on
/// never reads arrived (our council 000138 of 10 December 2026).
/// The newest of the session's from `on` begins them. Of the later
/// ones from where the last led, the oldest that itself led on
/// takes the session on: one that is to `on`, or that a later
/// carry is from where it is to. Where none of them led on, the
/// one that is to `listed`, the machine the node lists the
/// session on, does: of two ordered from one machine the session
/// went by one, and the other reads to a node that sees the
/// session elsewhere as carrying, never as failed or unused, so
/// the newest of them led a window two machines behind away from
/// where its session was listed (our council 000144). Where none
/// is to `listed`, or none was given, the newest does: the one
/// ordered again after a step that failed is the one that took
/// the session (our council 000139). And so again, and they lead
/// to where the last of those is to, nowhere where that is `on`
/// again. So a carry ordered later from another machine than `on`
/// that a later carry shows the session went on or back from, as
/// by a seat left there that says its id, is passed over unless
/// the carries lead the session back there before it (our council
/// 000140). The last machine the carries say it left for another
/// than `on` is not so held: with no later carry from where it
/// went, one ordered later from that machine leads where it is to
/// `listed`, so a seat left on it that orders a carry of the id
/// and is listed at that carry's end is followed, and one that
/// orders it back to `on` leads nowhere (our council 000142).
/// A carry back to `on` whose step failed reads as one that took
/// the session back, as it did to the walk before this one: they
/// lead nowhere though one ordered again after it took the
/// session on (our council 000143).
/// A carry between other machines that those don't lead to
/// counts for nothing, as one a seat elsewhere ordered of an id
/// it said. One the session refused moved it nowhere, which its
/// refusal says whatever the node sees: it is left out. A later
/// one that says no machine it is from or to is passed over, and
/// where the one that begins them says none it is to they lead
/// nowhere. When each was ordered is read as a time
/// ([`ordered_at`]).
fn led_from<'carries>(
    carries: &'carries [Value],
    id: &str,
    on: &str,
    listed: Option<&str>,
) -> Option<&'carries str> {
    fn said<'carry>(carry: &'carry Value, field: &str) -> Option<&'carry str> {
        carry.get(field).and_then(Value::as_str)
    }
    let mut of_it: Vec<&Value> = carries
        .iter()
        .filter(|carry| said(carry, "session") == Some(id))
        .filter(|carry| said(carry, "state") != Some("refused"))
        .collect();
    of_it.sort_by_key(|carry| ordered_at(carry));
    let first = of_it
        .iter()
        .rposition(|carry| said(carry, "from") == Some(on))?;
    let mut led = said(of_it.get(first).copied()?, "to")?;
    let legs: Vec<(&str, &str)> = of_it
        .iter()
        .copied()
        .skip(first + 1)
        .filter_map(|carry| Some((said(carry, "from")?, said(carry, "to")?)))
        .collect();
    let mut later = legs.as_slice();
    while led != on {
        let led_on = |(at, to): &(usize, &str)| {
            *to == on || later.iter().skip(at + 1).any(|(from, _)| from == to)
        };
        let from_there: Vec<(usize, &str)> = later
            .iter()
            .enumerate()
            .filter(|(_, (from, _))| *from == led)
            .map(|(at, (_, to))| (at, *to))
            .collect();
        let next = from_there
            .iter()
            .find(|leg| led_on(leg))
            .or_else(|| from_there.iter().rfind(|(_, to)| Some(*to) == listed));
        let Some(&(at, to)) = next.or(from_there.last()) else {
            break;
        };
        led = to;
        later = later.split_at(at + 1).1;
    }
    (led != on).then_some(led)
}

/// Whether the newest of `carries` of the session `id`, by when
/// each was ordered ([`ordered_at`]), takes it away from `on`: it
/// stands ordered,
/// carrying or arrived and is to another machine. The newest decides
/// whichever machine it is from. One that is to `on`, as the carry
/// that brought the session back is, says none takes it away,
/// whatever an older one from `on` says: read by that machine's
/// alone, a session carried away and back read as taken for good
/// (our council 000130 of 10 December 2026). And one from another
/// machine to a third, as of a session carried on from where it
/// went, takes it away still: read as no carry, it ended the hold
/// of a window that waited for the session (our council 000131).
fn taken_away(carries: &[Value], id: &str, on: &str) -> bool {
    fn said<'a>(carry: &'a Value, field: &str) -> Option<&'a str> {
        carry.get(field).and_then(Value::as_str)
    }
    let newest = carries
        .iter()
        .filter(|carry| said(carry, "session") == Some(id))
        .max_by_key(|carry| ordered_at(carry));
    newest.is_some_and(|carry| {
        let stands = matches!(
            said(carry, "state"),
            Some("ordered" | "carrying" | "arrived")
        );
        stands && said(carry, "to").is_some_and(|to| to != on)
    })
}

/// What a join whose words ended says of the session `name`, which
/// a carry takes from `on`, while it waits for where it went.
pub(super) fn carried_line(name: &str, on: &str) -> String {
    format!(
        "{name} is being carried from {on}. This window follows it once this machine's \
         node lists it."
    )
}

/// What a window that waited on a carry of the session `name` from
/// `on` says once this machine's node says none takes it any more.
pub(super) fn carried_no_more(name: &str, on: &str) -> String {
    format!("No carry takes {name} from {on} any more, so this window waits for it no more.")
}

/// What a window that waited on a carry of the session `name` says
/// once it has waited as long as it does and the node lists the
/// session nowhere yet, the carry still said to take it.
pub(super) fn listed_nowhere(name: &str) -> String {
    format!(
        "{name} is still listed nowhere. This window still follows it once this machine's \
         node lists it."
    )
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// A node's socket in `dir` that answers each ask of its carries
    /// with `records`, for as long as the test runs.
    fn carries_said(dir: &Path, records: &Value) -> PathBuf {
        use std::io::{BufRead as _, BufReader, Write as _};
        let node = dir.join("carries.sock");
        let listens = std::os::unix::net::UnixListener::bind(&node).expect("a node's socket");
        let answer = format!("{}\n", serde_json::json!({"id": 1, "records": records}));
        std::thread::spawn(move || {
            for asking in listens.incoming() {
                let Ok(asking) = asking else { return };
                let mut asks = BufReader::new(asking);
                // The hello, then the ask of the carries.
                let mut line = String::new();
                for _ in 0..2 {
                    line.clear();
                    let _ = asks.read_line(&mut line);
                }
                let _ = asks.into_inner().write_all(answer.as_bytes());
            }
        });
        node
    }

    /// A carry's record as a node says it, of the session 0e50.
    fn carry(at: &str, from: &str, to: &str, state: &str) -> Value {
        serde_json::json!({
            "kind": "carry", "at": at, "session": "0e50",
            "from": from, "to": to, "machine": from, "state": state,
        })
    }

    // What a node's carries say of a session joined on skiff had no
    // test of its own (our council 000136 of 10 December 2026). A
    // node judges how each carry stands from where it sees the
    // session run as it is asked, so the histories here are said
    // with the states a node gives them (our council 000138): the
    // newest of the session's takes it away while it stands and is
    // to another machine, one that failed or brought it back takes
    // it nowhere, and another session's says nothing of it.
    #[tokio::test]
    async fn a_session_is_taken_away_by_its_newest_carry_while_that_stands() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let says = |name: &str, records: Value| {
            let at = dir.path().join(name);
            std::fs::create_dir(&at).expect("a folder of its own");
            carries_said(&at, &records)
        };
        let (early, late) = ("2026-11-16T09:00:00Z", "2026-11-16T09:40:00Z");
        let taken = [
            (
                "carrying",
                serde_json::json!([carry(early, "skiff", "kestrel", "carrying")]),
            ),
            // Carried on: seen on tern, its first carry reads stuck.
            (
                "onward",
                serde_json::json!([
                    carry(early, "skiff", "kestrel", "stuck"),
                    carry(late, "kestrel", "tern", "arrived"),
                ]),
            ),
        ];
        for (name, records) in taken {
            let node = says(name, records);
            assert!(
                matches!(
                    carried(&node, "0e50", "skiff", None).await,
                    Carried::Taken { .. }
                ),
                "{name}: a carry takes it from skiff"
            );
        }
        let mut other = carry(early, "skiff", "kestrel", "arrived");
        other["session"] = serde_json::json!("a771");
        let nowhere = [
            ("none", serde_json::json!([])),
            (
                "failed",
                serde_json::json!([
                    carry(early, "skiff", "kestrel", "back"),
                    carry(late, "skiff", "kestrel", "failed"),
                ]),
            ),
            // Brought back: seen on skiff, its carry away reads back.
            (
                "back",
                serde_json::json!([
                    carry(early, "skiff", "kestrel", "back"),
                    carry(late, "kestrel", "skiff", "arrived"),
                ]),
            ),
            (
                "stuck",
                serde_json::json!([carry(early, "skiff", "kestrel", "stuck")]),
            ),
            ("another", serde_json::json!([other])),
        ];
        for (name, records) in nowhere {
            let node = says(name, records);
            assert!(
                matches!(
                    carried(&node, "0e50", "skiff", None).await,
                    Carried::Nowhere
                ),
                "{name}: no carry takes it from skiff"
            );
        }
    }

    /// Where a node that says `records` leads the session 0e50 from
    /// skiff, read through the ask a join makes of a node of its
    /// own under `dir`, and the account that answered.
    async fn led(dir: &Path, name: &str, records: Value) -> (Option<String>, Option<u32>) {
        let at = dir.join(name);
        std::fs::create_dir(&at).expect("a folder of its own");
        let node = carries_said(&at, &records);
        match carried(&node, "0e50", "skiff", None).await {
            Carried::Taken { to, by } => (to, by),
            Carried::Nowhere => panic!("{name}: no carry takes it from skiff"),
            Carried::Unheard => panic!("{name}: its node was never heard"),
        }
    }

    /// Five times a carry is ordered at, each later than the last.
    const ORDERED: [&str; 5] = [
        "2026-11-16T09:00:00Z",
        "2026-11-16T09:20:00Z",
        "2026-11-16T09:40:00Z",
        "2026-11-16T09:50:00Z",
        "2026-11-16T09:55:00Z",
    ];

    // Where a session's carries lead it had no case of its own: the
    // windows that follow or stay each take seconds, and read only
    // whether one moved (3FF1KI and our council 000139 of 10 December
    // 2026). Each history here is one a carry takes the session by,
    // read through the ask a join makes, which says too which
    // account answered.
    #[tokio::test]
    async fn a_sessions_carries_lead_it_from_the_machine_joined_to_where_the_last_is_to() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let [first, second, third, fourth, _] = ORDERED;
        let mut undated = carry(first, "skiff", "kestrel", "stuck");
        undated.as_object_mut().expect("a record").remove("at");
        let histories = [
            (
                "once",
                serde_json::json!([carry(first, "skiff", "kestrel", "carrying")]),
                "kestrel",
            ),
            (
                "onward",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "tern", "arrived"),
                ]),
                "tern",
            ),
            // A node lists its carries by the machine that ordered
            // each, never by when: they are put in order here.
            (
                "newest-first",
                serde_json::json!([
                    carry(second, "kestrel", "tern", "arrived"),
                    carry(first, "skiff", "kestrel", "stuck"),
                ]),
                "tern",
            ),
            // The newest from the machine joined begins them: one
            // that failed before it led nowhere.
            (
                "again",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "failed"),
                    carry(second, "skiff", "tern", "carrying"),
                ]),
                "tern",
            ),
            // Away from kestrel, back to it and away again.
            (
                "round",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "tern", "stuck"),
                    carry(third, "tern", "kestrel", "stuck"),
                    carry(fourth, "kestrel", "osprey", "arrived"),
                ]),
                "osprey",
            ),
            // One that says no time counts as the oldest, wherever
            // it is listed.
            (
                "undated-first",
                serde_json::json!([carry(second, "kestrel", "tern", "arrived"), undated]),
                "tern",
            ),
        ];
        let this = rustix::process::geteuid().as_raw();
        for (name, records, leads) in histories {
            let (to, by) = led(dir.path(), name, records).await;
            assert_eq!(to.as_deref(), Some(leads), "{name}: where they lead");
            assert_eq!(by, Some(this), "{name}: answered as this account");
        }
    }

    // A carry that those from the machine joined don't lead to, or
    // lead past, leads the session no further: one between two
    // other machines; one ordered later from a machine the carries
    // say the session went on from, as a seat left there that says
    // its id orders (our council 000140 of 10 December 2026); one
    // from where the session was led, ordered before it was led
    // there (3FF1KI), or saying no time, which counts as before;
    // one that says no machine it is to. Of two from one machine
    // that each led on, the older takes it (our council 000142).
    #[tokio::test]
    async fn a_carry_a_sessions_own_lead_past_leads_it_no_further() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let [first, second, third, fourth, fifth] = ORDERED;
        let mut unsaid = carry(second, "kestrel", "tern", "stuck");
        unsaid.as_object_mut().expect("a record").remove("to");
        let mut undated = carry(second, "kestrel", "tern", "stuck");
        undated.as_object_mut().expect("a record").remove("at");
        let histories = [
            (
                "beside",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "osprey", "wren", "arrived"),
                ]),
                "kestrel",
            ),
            (
                "behind-it",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "tern", "stuck"),
                    carry(third, "tern", "osprey", "stuck"),
                    carry(fourth, "kestrel", "wren", "arrived"),
                ]),
                "osprey",
            ),
            (
                "older-from-there",
                serde_json::json!([
                    carry(first, "kestrel", "tern", "stuck"),
                    carry(second, "skiff", "kestrel", "carrying"),
                ]),
                "kestrel",
            ),
            (
                "undated-from-there",
                serde_json::json!([carry(first, "skiff", "kestrel", "carrying"), undated]),
                "kestrel",
            ),
            (
                "unsaid",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    unsaid,
                    carry(third, "kestrel", "tern", "arrived"),
                ]),
                "tern",
            ),
            (
                "two-led-on",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "tern", "stuck"),
                    carry(third, "tern", "osprey", "stuck"),
                    carry(fourth, "kestrel", "wren", "stuck"),
                    carry(fifth, "wren", "tern", "arrived"),
                ]),
                "osprey",
            ),
        ];
        for (name, records, leads) in histories {
            let (to, _) = led(dir.path(), name, records).await;
            assert_eq!(to.as_deref(), Some(leads), "{name}: where they lead");
        }
    }

    // Carries lead a session nowhere from the machine joined where
    // none is from it, where its own was refused, where the newest
    // from it says no machine it is to, and where they end on it
    // again: there and back, whatever is ordered later from the
    // machine it came back from (our council 000140).
    #[tokio::test]
    async fn carries_that_end_on_the_machine_joined_or_never_left_it_lead_nowhere() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let [first, second, third, ..] = ORDERED;
        let mut unsaid = carry(second, "skiff", "kestrel", "stuck");
        unsaid.as_object_mut().expect("a record").remove("to");
        let histories = [
            (
                "begins-unsaid",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    unsaid,
                    carry(third, "osprey", "wren", "arrived"),
                ]),
            ),
            (
                "elsewhere",
                serde_json::json!([carry(first, "osprey", "kestrel", "arrived")]),
            ),
            (
                "refused",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "refused"),
                    carry(second, "osprey", "kestrel", "arrived"),
                ]),
            ),
            (
                "back",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "skiff", "stuck"),
                    carry(third, "osprey", "wren", "arrived"),
                ]),
            ),
            (
                "back-and-behind-it",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "skiff", "stuck"),
                    carry(third, "kestrel", "wren", "arrived"),
                ]),
            ),
        ];
        for (name, records) in histories {
            let (to, _) = led(dir.path(), name, records).await;
            assert_eq!(to, None, "{name}: they lead nowhere");
        }
    }

    // A carry ordered from where the last led was taken to have
    // moved the session though it never did: one whose step failed
    // reads carrying, then stuck, once the session is seen on a
    // third machine, since a node judges it from that listing. A
    // carry ordered again from the same machine to another was then
    // passed over, and a window stayed that main had followed (our
    // council 000139 of 10 December 2026). Where none from where
    // the last led itself led on, the newest of them takes the
    // session on.
    #[tokio::test]
    async fn a_carry_ordered_again_from_where_the_last_led_takes_the_session_on() {
        let dir = crate::stand_in::short_folder();
        let records = serde_json::json!([
            carry("2026-11-16T09:00:00Z", "skiff", "kestrel", "stuck"),
            carry("2026-11-16T09:20:00Z", "kestrel", "tern", "stuck"),
            carry("2026-11-16T09:40:00Z", "kestrel", "osprey", "arrived"),
        ]);
        let (to, _) = led(dir.path(), "again", records).await;
        assert_eq!(
            to.as_deref(),
            Some("osprey"),
            "the carry to tern never took it there"
        );
        // Only a carry ordered after one shows that one led on: a
        // carry from tern ordered before the one to tern shows
        // nothing of it (our council 000143).
        let records = serde_json::json!([
            carry("2026-11-16T09:00:00Z", "skiff", "kestrel", "stuck"),
            carry("2026-11-16T09:10:00Z", "tern", "wren", "stuck"),
            carry("2026-11-16T09:20:00Z", "kestrel", "tern", "stuck"),
            carry("2026-11-16T09:40:00Z", "kestrel", "osprey", "arrived"),
        ]);
        let (to, _) = led(dir.path(), "again-past-an-older", records).await;
        assert_eq!(
            to.as_deref(),
            Some("osprey"),
            "a carry from tern ordered before it took nothing on"
        );
    }

    // When each carry was ordered was read as the letters its
    // record says, and a node stamps to the part of a second it
    // reads: of two in one second, one on the second read as the
    // newer, whichever it was (KP0L6A and our council 000140 of 10
    // December 2026). A carry on ordered half a second after the
    // one it follows then led nowhere; and where the one it
    // follows read stuck, as a node says it half an hour on, no
    // carry was seen to take the session at all (our council
    // 000142).
    #[tokio::test]
    async fn carries_ordered_within_one_second_lead_in_the_order_of_their_times() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let records = serde_json::json!([
            carry("2026-11-16T09:00:00Z", "skiff", "kestrel", "stuck"),
            carry("2026-11-16T09:00:00.5Z", "kestrel", "tern", "arrived"),
        ]);
        let (to, _) = led(dir.path(), "within", records).await;
        assert_eq!(to.as_deref(), Some("tern"), "the carry on is the newer");
    }

    // The newest carry from the machine joined begins them whatever
    // the older ones showed of the session; a carry of another
    // session counts for nothing in where they lead; and one whose
    // time reads as none counts as the oldest, as one that says
    // none does (our council 000144 of 10 December 2026).
    #[tokio::test]
    async fn carries_lead_by_the_newest_from_the_machine_joined_and_the_sessions_own_alone() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let [first, second, third, ..] = ORDERED;
        let mut anothers = carry(second, "kestrel", "tern", "arrived");
        anothers["session"] = serde_json::json!("77aa");
        let histories = [
            (
                "anew",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "tern", "stuck"),
                    carry(third, "skiff", "wren", "arrived"),
                ]),
                "wren",
            ),
            (
                "anothers",
                serde_json::json!([carry(first, "skiff", "kestrel", "carrying"), anothers]),
                "kestrel",
            ),
            (
                "unread-from-there",
                serde_json::json!([
                    carry("soon", "kestrel", "tern", "stuck"),
                    carry(first, "skiff", "kestrel", "carrying"),
                ]),
                "kestrel",
            ),
        ];
        for (name, records, leads) in histories {
            let (to, _) = led(dir.path(), name, records).await;
            assert_eq!(to.as_deref(), Some(leads), "{name}: where they lead");
        }
    }

    // A window is moved at once only on the word of the join's own
    // account, and nothing failed with that taken out (KP0L6A and our
    // council 000139 of 10 December 2026). No test can answer as
    // another account, so what is read of an answer is held here.
    #[test]
    fn carries_lead_a_window_only_where_its_own_account_said_them() {
        let taken = |to: Option<&str>, by| Carried::Taken {
            to: to.map(str::to_owned),
            by,
        };
        assert!(
            taken(Some("kestrel"), Some(7)).leads_to("kestrel", 7),
            "its own account's word of where they lead"
        );
        assert!(
            !taken(Some("kestrel"), Some(8)).leads_to("kestrel", 7),
            "another account's word"
        );
        assert!(
            !taken(Some("kestrel"), None).leads_to("kestrel", 7),
            "no account said"
        );
        assert!(
            !taken(Some("tern"), Some(7)).leads_to("kestrel", 7),
            "they lead elsewhere"
        );
        assert!(
            !taken(None, Some(7)).leads_to("kestrel", 7),
            "they lead nowhere"
        );
        assert!(!Carried::Nowhere.leads_to("kestrel", 7), "none takes it");
        assert!(!Carried::Unheard.leads_to("kestrel", 7), "none was heard");
    }
}
