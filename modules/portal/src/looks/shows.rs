//! The looks that ask nothing of him. A cell whose session wants him
//! only for one of these needs him for nothing he can do where
//! nothing here opens what it points at: the key that goes to the
//! next cell that needs him passes it, and the line counts it out
//! (window/waiting.rs). He walked by that key onto three cells of
//! sessions on other machines whose looks asked nothing back and
//! had nothing on his own to open, and typed to each to ask why he
//! was there (16 December 2026).

use daemon_serve::watch::Held;
use serde_json::Value;
use terminal_kit::Failure;

use super::{Look, among};
use crate::cells::{self, Cell, Order, Standing, Waits, Wants};
use crate::finder::{self, Opening};

/// The looks among `sessions` that are the wants of `wants` and
/// ask him nothing but to have seen them, each under its cell's
/// address: read from what the node lists of its sessions' waits
/// (`node::waits`). A want that is no look is none of them, nor a
/// look that offers him a choice or takes words of his: its cell
/// needs him.
pub fn only(wants: &Wants, sessions: &[Value]) -> Vec<Look> {
    let cell = |id: &str| {
        let want = wants.iter().find(|want| want.session == id)?;
        Some((want.address.clone(), want.address.clone()))
    };
    let mut looks = among(sessions, cells::now(), cell);
    looks.retain(|look| look.address.is_some() && !look.asks && !look.offers.words);
    looks
}

/// Stands each of `all` that needs him only for such a look, as
/// `only` says of its address, as a cell that shows him one: a list
/// then places it among the cells that don't need him and marks it
/// as a look, so its first row is the cell the key that goes to
/// the next one that needs him goes to. A cell that stands any
/// other way is left as the node says it.
pub fn stand(all: &mut [Cell], only: impl Fn(&str) -> bool) {
    let shows = |cell: &&mut Cell| cell.standing == Standing::NeedsYou && only(&cell.address);
    for cell in all.iter_mut().filter(shows) {
        cell.standing = Standing::Shows;
    }
}

/// The cells `held` as a list stands them, `shows` being the looks
/// read for them that ask nothing of him ([`only`], [`stand`]).
pub fn listed(held: &Held, shows: &[Look]) -> Vec<Cell> {
    let mut all = cells::sessions(held);
    stand(&mut all, |address| {
        let its = |look: &Look| look.address.as_deref() == Some(address);
        shows.iter().any(its)
    });
    all
}

/// The cell a portal asked for no cell opens on ([`finder::opening`]),
/// picked among the cells as a list stands them by what was `read`
/// with the waits, and given back standing as the node says it: a
/// window marks and counts its own cell by the node's word.
///
/// # Errors
///
/// What [`finder::opening`] failed with.
pub fn opening<Joins>(
    held: &Held,
    read: Option<&(Waits, Vec<Look>)>,
    last: Option<&str>,
    joins: impl Fn(&Cell) -> Result<Result<Joins, Failure>, Failure>,
) -> Result<Opening<Joins>, Failure> {
    let (since, shows) = read.cloned().unzip();
    let all = listed(held, &shows.unwrap_or_default());
    let mut opening = finder::opening(&all, &Order::of(held, since), last, joins)?;
    if let Some(cell) = cells::at(held, &opening.cell.address) {
        opening.cell = cell;
    }
    Ok(opening)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::tests::cut_to;
    use super::*;
    use crate::cells::Want;
    use crate::finder;
    use crate::line::standing_mark;
    use crate::node::WAITS;

    /// A session as the node holds one whose want is a look at
    /// `target`, offering `choices` and taking his words or not.
    fn wanting(id: &str, target: &str, choices: &Value, words: bool) -> Value {
        let look = json!({"title": "What changed", "kind": "file", "target": target});
        json!({"key": format!("session:{id}"), "kind": "session", "here": false,
            "model": "a model", "wants": {"kind": "look", "since": "2026-12-16T19:57:40Z",
            "said": "Look: What changed", "asked": "Look: What changed",
            "ask": {"look": look, "choices": choices, "allowOther": words, "raised": 2}}})
    }

    /// The cell `address` of the session `id`, wanting him.
    fn want(address: &str, id: &str) -> Want {
        Want {
            address: address.to_owned(),
            session: id.to_owned(),
            asks: "Look: What changed".to_owned(),
        }
    }

    /// `sessions` each cut to what the node is asked for of a wait.
    fn listed(sessions: &[Value]) -> Vec<Value> {
        let cut = |session: &Value| cut_to(session, &WAITS);
        sessions.iter().map(cut).collect()
    }

    #[test]
    fn a_cell_stood_as_showing_a_look_is_opened_by_no_bare_portal_before_one_that_asks() {
        let cell = |address: &str, standing: Standing| Cell {
            address: address.to_owned(),
            name: address.to_owned(),
            session: address.to_owned(),
            standing,
            quest: String::new(),
        };
        let mut all = vec![
            cell("SEEN01", Standing::NeedsYou),
            cell("ASKS01", Standing::NeedsYou),
            cell("STUCK1", Standing::Stuck),
        ];
        stand(&mut all, |address| address != "ASKS01");
        let (seen, stuck) = (all[0].standing, all[2].standing);
        assert_eq!(seen.word(), "shows you a look", "what its row says");
        let look: (&[&str], &str) = (&["look"], "muted");
        assert_eq!(standing_mark(seen), look, "what its row wears");
        assert_eq!(stuck, Standing::Stuck, "a cell that needed him for nothing");
        // The one that shows has waited longest, which places it
        // nowhere: the one that asks is the first listed, and the
        // one a portal asked for no cell opens on.
        let waits = [
            ("SEEN01", "2026-12-08T08:00:00"),
            ("ASKS01", "2026-12-08T10:00:00"),
        ];
        let waits: Waits = waits
            .map(|(address, since)| (address.into(), since.into()))
            .into();
        let order = Order {
            waits,
            ..Order::default()
        };
        let listed: Vec<String> = finder::matching(&all, "", &order)
            .into_iter()
            .map(|cell| cell.address)
            .collect();
        assert_eq!(listed[0], "ASKS01", "the list's first row of {listed:?}");
        let opening = finder::opening(&all, &order, None, |_| Ok(Ok(())));
        let opening = opening.expect("a cell opens");
        assert_eq!(
            opening.cell.address, "ASKS01",
            "what a bare portal opens on"
        );
        assert!(!opening.chooses, "the finder floats over a cell that asks");
        // With none that asks, it opens as any cell he didn't come
        // for does: the finder over it, for him to choose.
        let opening = finder::opening(&all[..1], &order, None, |_| Ok(Ok(())));
        let opening = opening.expect("a cell opens");
        assert!(
            opening.chooses,
            "a cell that asks nothing opened as one he came for"
        );
    }

    #[test]
    fn only_a_look_that_offers_no_pick_and_takes_no_words_asks_nothing_of_him() {
        let seen = json!([{"value": "seen"}]);
        let picks = json!([{"value": "keep"}, {"value": "drop"}]);
        let sessions = [
            wanting("s1", "/work/notes/seen.md", &seen, false),
            wanting("s2", "/work/notes/picked.md", &picks, false),
            wanting("s3", "/work/notes/worded.md", &seen, true),
            wanting("s4", "/work/notes/unheld.md", &seen, false),
            json!({"key": "session:s5", "kind": "session", "wants": {"kind": "question",
                "since": "2026-12-16T19:57:40Z", "said": "Run it now?"}}),
        ];
        let wants = vec![
            want("SEEN01", "s1"),
            want("PICK01", "s2"),
            want("WORD01", "s3"),
            want("ASKS01", "s5"),
        ];
        // How long ago each was wanted is the clock's to say, and
        // no part of what a look is read from.
        let read = |sessions: &[Value]| {
            let mut looks = only(&wants, sessions);
            for look in &mut looks {
                look.ago.clear();
            }
            looks
        };
        let shown = read(&listed(&sessions));
        let cells: Vec<Option<&str>> = shown.iter().map(|look| look.address.as_deref()).collect();
        let why = "what asks nothing of him: a look that offers a pick, one that takes his \
                   words, a question and a session no cell here is of are none of them";
        assert_eq!(cells, [Some("SEEN01")], "{why}");
        // The node is asked for all a look is read from: one read
        // from its answer is the one read from the session whole.
        assert_eq!(shown, read(&sessions), "the ask left out what a look holds");
        assert!(
            shown[0].answer.is_some(),
            "nothing tells its session he saw it"
        );
    }
}
