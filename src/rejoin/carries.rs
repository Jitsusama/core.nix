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
