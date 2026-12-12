//! The shape an ask for a session's entries is held to before any
//! reader hears it, and the words it is refused in where it is out
//! of it.
//!
//! A node holds every ask to it, its own asker's and one made over a
//! link, and the command holds what it was typed to it before it
//! asks a node, so the three refuse in the same words. Each refusal
//! of a page ends with the command that asks for what the ask could
//! have meant, as it is typed, every word of it mended at once, so
//! an asker that types it is refused for its shape no second time.
//! It names the realm it is said in, a node's own or the one the
//! command was asked in, so it asks the node that refused.
//! An ask sent to a socket says the same words by the names
//! PROTOCOL.md gives them.

use super::recall;
use crate::wire::Entries;

/// The most of a log's last entries one ask says it wants
/// ([`Entries::last`]): a page a portal shows at once, and few
/// enough that a reader which holds them all to count them holds
/// little.
pub const LAST_MOST: u32 = 2000;

/// Holds `asked` to what a reader is handed, as a node does before
/// it runs one and the command does before it asks a node, `realm`
/// the realm each command it says back names.
///
/// # Errors
///
/// Why it is none a reader is handed, in the words its asker is
/// refused in: a name in it is no id, or its page is out of shape
/// ([`unpaged`]).
pub fn unasked(asked: &Entries, realm: &str) -> Result<(), String> {
    if !recall::plain(&asked.session) {
        return Err(format!(
            "a session is named by its id, of letters, digits, - and _, {} at most",
            recall::ID_LONGEST
        ));
    }
    // An entry to read on after beside one to read before is
    // refused whole, whatever it names ([`unpaged`]), and the
    // command said back names none: so beside a `before`, that
    // alone is held to an id here.
    let named = [(&asked.before, "before"), (&asked.after, "after")];
    let held = if asked.before.is_some() {
        &named[..1]
    } else {
        &named[..]
    };
    for (entry, which) in held {
        if entry.as_ref().is_some_and(|id| !recall::plain(id)) {
            return Err(format!(
                "the entry to read {which} is named by its id, of letters, digits, - and _, \
                 {} at most: where ID stands, say the id a reader said of an entry, in `{}`",
                recall::ID_LONGEST,
                typed(&mended(asked), realm)
            ));
        }
    }
    unpaged(asked, realm)
}

/// Why the page `asked` says it wants is none: how many of the
/// last entries is no count from one to [`LAST_MOST`]; it names an
/// entry to read before and no count, which would ask for all a
/// log held before it; it names one and follows, where what is
/// written next comes after that entry and so is never in the page;
/// or it names one and an entry to read on after, where a page is
/// counted back from the one and so begins after none. Each ends
/// with the command that works, in `realm`.
fn unpaged(asked: &Entries, realm: &str) -> Result<(), String> {
    let works = || typed(&mended(asked), realm);
    if asked
        .last
        .is_some_and(|last| !(1..=LAST_MOST).contains(&last))
    {
        return Err(format!(
            "an ask for the last of a session's entries says how many, from 1 to {LAST_MOST}: \
             the most is `{}`",
            works()
        ));
    }
    if asked.before.is_none() {
        return Ok(());
    }
    if asked.last.is_none() {
        return Err(format!(
            "an ask for the entries before one says how many of the last it wants, from 1 \
             to {LAST_MOST}: the most is `{}`",
            works()
        ));
    }
    if asked.follow {
        return Err(format!(
            "an ask for the entries before one follows nothing: what is written next comes \
             after it; that page, unfollowed, is `{}`",
            works()
        ));
    }
    if asked.after.is_some() {
        return Err(format!(
            "an ask for the entries before one reads on after none: its page is counted \
             back from that one; that page, read on after none, is `{}`",
            works()
        ));
    }
    Ok(())
}

/// `asked` with each word a page is refused by mended, so that what
/// is left is an ask a node answers: a count out of range, or none
/// beside an entry to read before, is the most; a page before an
/// entry follows nothing and reads on after none.
fn mended(asked: &Entries) -> Entries {
    let paged = asked.before.is_some();
    let last = match asked.last {
        Some(last) if (1..=LAST_MOST).contains(&last) => Some(last),
        None if !paged => None,
        _ => Some(LAST_MOST),
    };
    Entries {
        session: asked.session.clone(),
        after: asked.after.clone().filter(|_| !paged),
        follow: asked.follow && !paged,
        last,
        before: asked.before.clone(),
        lean: asked.lean,
    }
}

/// The command that asks `asked` of the node of `realm`, as it is
/// typed. A name in it that is no id stands as `ID`, so nothing an
/// asker said that can't name an entry is said back as part of a
/// command; and so does one that opens with `-`, which the command
/// would read as a flag where it is typed after a word.
fn typed(asked: &Entries, realm: &str) -> String {
    let id = |id: &str| {
        let typed = recall::plain(id) && !id.starts_with('-');
        if typed { id } else { "ID" }.to_owned()
    };
    let mut words = vec![
        format!("mycelium --realm {realm} entries"),
        id(&asked.session),
    ];
    if let Some(after) = &asked.after {
        words.push(format!("--after {}", id(after)));
    }
    if let Some(last) = asked.last {
        words.push(format!("--last {last}"));
    }
    if let Some(before) = &asked.before {
        words.push(format!("--before {}", id(before)));
    }
    if asked.follow {
        words.push("--follow".to_owned());
    }
    if asked.lean {
        words.push("--lean".to_owned());
    }
    words.join(" ")
}

/// The command that reads on after `after`, the last entry a page
/// before an entry was sent whole before it was cut, as it is
/// typed. Such a page can't be asked on as it was, since an entry
/// to read on after beside one to read before is refused, so this
/// names neither the entry it was to end before nor its count. It
/// asks the node of `realm`, the one that cut it.
pub(super) fn on_after(asked: &Entries, after: &str, realm: &str) -> String {
    let on = Entries {
        session: asked.session.clone(),
        after: Some(after.to_owned()),
        follow: false,
        last: None,
        before: None,
        lean: asked.lean,
    };
    typed(&on, realm)
}
