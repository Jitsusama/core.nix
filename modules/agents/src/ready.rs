//! The mycelium's places, each made ready only while something watches
//! it. A place is a pure making from the realm (realm.rs) to its rows in
//! the order shown and the records beside them; this keeps what each was
//! last told as, so a watch hears only the rows that moved, and lets a
//! place go whole once nothing watches it. With a thousand cells nothing
//! is made for a cell no place shows, and a shut launcher costs the one
//! record it still watches.
//!
//! A place's name is its parts joined by `/`, the first naming what
//! makes it (`cells`, `cell/TIDE01`, `lens/network/repo.kelp`). A name
//! holds no colon, since daemon-serve reads a key's place as what stands
//! between its first two, so a part is written with `%`, `:` and `/` as
//! `%25`, `%3A` and `%2F`. A record watched by its key (a drawer, the
//! home row's summary) is made while that key is watched.
//!
//! A place is made apart from being kept, so the loop makes every place
//! watched with nothing here held, and the thread of a watch beginning
//! makes the one place it names beside it (watching.rs). What that
//! thread made first is kept until a making of the loop's has had the
//! chance to see its watch, which may have begun after the loop last
//! asked what is watched.

use std::collections::{BTreeMap, BTreeSet};

use ready_rows::kept::{Kept, Moved};
use serde_json::{Value, json};

use crate::realm::Realm;

/// A place as one making has it: its rows in the order shown, each with
/// its `key` and no `order`, and the whole records served beside them.
#[derive(Debug, Default, PartialEq)]
pub struct Made {
    pub rows: Vec<Value>,
    pub beside: Vec<Value>,
}

/// What makes a place, handed the parts of its name after the first; none
/// where they name nothing it can make, which is served as no rows.
pub type Maker = fn(&Realm, &[String]) -> Option<Made>;

/// What makes a record watched by its key, handed the key after its
/// prefix; none where it names nothing.
pub type Keyed = fn(&Realm, &str) -> Option<Value>;

/// What makes each place, by the first part of its name, and each record
/// watched by key, by the start of its key.
#[derive(Clone, Copy, Debug)]
pub struct Makers {
    pub places: &'static [(&'static str, Maker)],
    pub keyed: &'static [(&'static str, Keyed)],
}

/// The places the daemon serves so, and the records it serves by key.
pub const MAKERS: Makers = Makers {
    places: &[
        (crate::mycelium::PLACE, crate::surveyed::top),
        (crate::cells_place::PLACE, crate::cells_place::made),
        (crate::cell_page::PLACE, crate::cell_page::made),
        (crate::lens::PLACE, crate::lens::made),
        ("networks", crate::surveyed::networks),
        ("network", crate::surveyed::network),
        ("machines", crate::surveyed::machines),
        ("machine", crate::surveyed::machine),
        ("health", crate::starts_stopped::health),
        ("footprint", crate::surveyed::footprint),
        (crate::carried_place::PLACE, crate::carried_place::made),
    ],
    keyed: &[
        (crate::mycelium::SUMMARY, crate::mycelium::summary),
        (crate::mycelium::DRAWER, crate::mycelium::drawer),
        (crate::cell_page::DRAWER, crate::cell_page::drawer),
        (crate::network_page::DRAWER, crate::surveyed::network_drawer),
        (crate::machine_page::DRAWER, crate::surveyed::machine_drawer),
        (crate::starts_stopped::DRAWER, crate::starts_stopped::drawer),
    ],
};

impl Makers {
    /// What makes the place `name`, with the parts it's handed.
    fn place(&self, name: &str) -> Option<(Maker, Vec<String>)> {
        let parts = parts(name);
        let (_, maker) = self.places.iter().find(|(first, _)| *first == parts[0])?;
        Some((*maker, parts[1..].to_vec()))
    }

    /// What makes the record at `key`, with what of the key it's handed.
    fn key<'a>(&self, key: &'a str) -> Option<(Keyed, &'a str)> {
        self.keyed
            .iter()
            .find_map(|(prefix, maker)| Some((*maker, key.strip_prefix(prefix)?)))
    }

    /// The place `name` as `realm` makes it now, and no rows where it
    /// names nothing these make.
    pub fn made(&self, realm: &Realm, name: &str) -> Made {
        self.place(name)
            .and_then(|(maker, rest)| maker(realm, &rest))
            // Here, so every place's headline says a node away the
            // same way, whoever made it.
            .map(|made| crate::page::hushed(realm, made))
            .unwrap_or_default()
    }

    /// Each record of `keys` that `realm` has something to say of now.
    pub fn records(&self, realm: &Realm, keys: &BTreeSet<String>) -> Vec<Value> {
        let made = keys.iter().filter_map(|key| {
            let (maker, rest) = self.key(key)?;
            maker(realm, rest)
        });
        made.collect()
    }

    /// Whether `name`, a place's or a key, is one of these to make. A key
    /// holds a colon and a place's name never does.
    pub fn makes(&self, name: &str) -> bool {
        if name.contains(':') {
            self.key(name).is_some()
        } else {
            self.place(name).is_some()
        }
    }
}

/// The name of the place of these parts.
pub fn named(parts: &[&str]) -> String {
    let written: Vec<String> = parts
        .iter()
        .map(|part| {
            part.replace('%', "%25")
                .replace(':', "%3A")
                .replace('/', "%2F")
        })
        .collect();
    written.join("/")
}

/// The parts of a place's name, each as it was before it was written.
pub fn parts(place: &str) -> Vec<String> {
    place
        .split('/')
        .map(|part| {
            part.replace("%2F", "/")
                .replace("%3A", ":")
                .replace("%25", "%")
        })
        .collect()
}

/// The key of the row `id` of `place`.
pub fn key(place: &str, id: &str) -> String {
    format!("row:{place}:{id}")
}

/// The record of a place's headline.
pub fn head(place: &str, head: &Value) -> Value {
    json!({ "key": format!("head:{place}"), "kind": "head", "head": head })
}

/// What is watched now: the places whose rows or headline a watch holds,
/// and the keys watched one by one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Watched {
    pub places: BTreeSet<String>,
    pub keys: BTreeSet<String>,
}

impl Watched {
    /// Whether nothing is.
    pub fn is_empty(&self) -> bool {
        self.places.is_empty() && self.keys.is_empty()
    }

    /// Adds `name`, a key where it holds a colon and else a place's.
    pub fn add(&mut self, name: String) {
        if name.contains(':') {
            self.keys.insert(name);
        } else {
            self.places.insert(name);
        }
    }

    /// Every name watched, places' and keys alike.
    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.places.iter().chain(&self.keys)
    }
}

/// Every place and keyed record as last told.
#[derive(Debug)]
pub struct Ready {
    makers: Makers,
    places: BTreeMap<String, Kept>,
    keyed: Kept,
    /// The places a watch's own thread made first that no making of the
    /// loop's has kept since, so none is let go for a watch the loop
    /// hadn't heard of when it asked what is watched.
    first: BTreeSet<String>,
}

impl Default for Ready {
    fn default() -> Self {
        Self::of(MAKERS)
    }
}

impl Ready {
    /// Nothing told yet, of what `makers` make.
    pub fn of(makers: Makers) -> Self {
        Self {
            makers,
            places: BTreeMap::new(),
            keyed: Kept::default(),
            first: BTreeSet::new(),
        }
    }

    /// What makes these places.
    pub fn makers(&self) -> Makers {
        self.makers
    }

    /// Whether nothing is held, so nothing would be let go.
    pub fn is_empty(&self) -> bool {
        self.places.is_empty() && self.keyed.all().next().is_none()
    }

    /// Makes what is `watched` from `realm`, and lets go what no longer
    /// is, answering what a watch must be told.
    pub fn take(&mut self, realm: &Realm, watched: &Watched) -> Moved {
        let places = watched.places.iter();
        let places = places.map(|name| (name.clone(), self.makers.made(realm, name)));
        let keyed = self.makers.records(realm, &watched.keys);
        self.taken(watched, places.collect(), keyed)
    }

    /// Keeps `places` and `keyed`, which are what is `watched` as it
    /// was just made, and lets go what no longer is, answering what a
    /// watch must be told. A place first made by its watch's own thread
    /// is kept through the one taking after, watched or not.
    pub fn taken(
        &mut self,
        watched: &Watched,
        places: Vec<(String, Made)>,
        keyed: Vec<Value>,
    ) -> Moved {
        let first = std::mem::take(&mut self.first);
        let mut moved = Moved::default();
        let mut told = |more: Moved| {
            moved.changed.extend(more.changed);
            moved.gone.extend(more.gone);
        };
        self.places.retain(|name, kept| {
            let stays = watched.places.contains(name) || first.contains(name);
            if !stays {
                told(Moved {
                    changed: Vec::new(),
                    gone: kept.let_go(),
                });
            }
            stays
        });
        for (name, made) in places {
            let kept = self.places.entry(name).or_default();
            told(kept.take(made.rows, made.beside));
        }
        told(self.keyed.take(Vec::new(), keyed));
        moved
    }

    /// The session each cell's row of the place `name` names, as it was
    /// last told, by pi's id for it, beside that row's order; none of a
    /// place not held.
    pub fn sessions(&self, name: &str) -> Vec<(i64, String)> {
        let records = self.places.get(name).into_iter().flat_map(Kept::all);
        let sessions = records.filter_map(|record| {
            let row = &record["row"];
            let session = row["held"]["session"].as_str()?;
            Some((row["order"].as_i64()?, session.to_owned()))
        });
        sessions
            .filter(|(_, session)| !session.is_empty())
            .collect()
    }

    /// Claims the place `name` for a watch beginning on it, so the one
    /// taking after keeps it whatever the loop knew then of what is
    /// watched, and answers whether it is held already, with nothing
    /// for the watch's thread to make.
    pub fn claimed(&mut self, name: &str) -> bool {
        self.first.insert(name.to_owned());
        self.places.contains_key(name)
    }

    /// Keeps `made`, the place `name` as the thread of a watch beginning
    /// made it, answering what that watch must be told; none where the
    /// place is held already, which the loop made from nothing older.
    pub fn first(&mut self, name: &str, made: Made) -> Option<Moved> {
        if self.places.contains_key(name) {
            return None;
        }
        self.first.insert(name.to_owned());
        let kept = self.places.entry(name.to_owned()).or_default();
        Some(kept.take(made.rows, made.beside))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inputs::Inputs;

    fn rows(_: &Realm, rest: &[String]) -> Option<Made> {
        let place = named(
            &std::iter::once("tides")
                .chain(rest.iter().map(String::as_str))
                .collect::<Vec<_>>(),
        );
        if rest.first().is_some_and(|part| part == "none") {
            return None;
        }
        Some(Made {
            rows: vec![
                json!({"key": key(&place, "high"), "place": place, "name": "High"}),
                json!({"key": key(&place, "low"), "place": place, "name": "Low"}),
            ],
            beside: vec![head(&place, &json!({"said": "2 tides"}))],
        })
    }

    fn drawer(_: &Realm, rest: &str) -> Option<Value> {
        (rest != "none").then(|| {
            json!({"key": format!("drawer:tide:{rest}"), "kind": "drawer",
                "drawer": {"title": rest}})
        })
    }

    const TIDES: Makers = Makers {
        places: &[("tides", rows)],
        keyed: &[("drawer:tide:", drawer)],
    };

    fn watched(places: &[&str], keys: &[&str]) -> Watched {
        let owned = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        Watched {
            places: owned(places),
            keys: owned(keys),
        }
    }

    /// What taking `watched` tells, as the keys changed and those gone.
    fn taking(ready: &mut Ready, watched: &Watched) -> (Vec<String>, Vec<String>) {
        let inputs = Inputs::default();
        let moved = inputs.knowing(0, |known| {
            ready.take(&Realm::of(&inputs, known, 0), watched)
        });
        let keys = moved
            .changed
            .iter()
            .map(|record| record["key"].as_str().unwrap_or("").to_owned())
            .collect();
        (keys, moved.gone)
    }

    #[test]
    fn a_place_is_named_by_its_parts_and_read_back_as_they_were() {
        assert_eq!(named(&["cells"]), "cells");
        assert_eq!(
            named(&["lens", "standing", "moving"]),
            "lens/standing/moving"
        );
        let name = named(&["network", "tree.kelp:jitsusama/tides", "50%"]);
        assert_eq!(
            name, "network/tree.kelp%3Ajitsusama%2Ftides/50%25",
            "a part's colon, slash and percent are written so the name holds none of its own"
        );
        assert_eq!(
            parts(&name),
            ["network", "tree.kelp:jitsusama/tides", "50%"],
            "and read back as they were"
        );
        assert_eq!(
            parts(&named(&["a%2Fb"])),
            ["a%2Fb"],
            "a part that reads like a written one comes back as itself"
        );
        assert_eq!(
            key("cell/TIDE01", "cell:REEF02"),
            "row:cell/TIDE01:cell:REEF02"
        );
    }

    #[test]
    fn a_place_is_made_only_while_watched_and_let_go_whole_after() {
        let mut ready = Ready::of(TIDES);
        assert!(
            ready.is_empty(),
            "nothing is held before anything is watched"
        );
        let (told, gone) = taking(&mut ready, &watched(&["tides/dory"], &[]));
        assert_eq!(
            told,
            [
                "head:tides/dory",
                "row:tides/dory:high",
                "row:tides/dory:low"
            ],
            "the place watched is told whole, its headline beside its rows"
        );
        assert!(gone.is_empty(), "nothing was told before");
        let (told, gone) = taking(&mut ready, &watched(&["tides/dory", "tides/skiff"], &[]));
        assert_eq!(
            told,
            [
                "head:tides/skiff",
                "row:tides/skiff:high",
                "row:tides/skiff:low"
            ],
            "a second page is made beside the first, which is told nothing again"
        );
        assert!(gone.is_empty(), "both are held at once");
        let (told, gone) = taking(&mut ready, &watched(&["tides/skiff"], &[]));
        assert!(told.is_empty(), "the one still watched reads as it did");
        assert_eq!(
            gone,
            [
                "head:tides/dory",
                "row:tides/dory:high",
                "row:tides/dory:low"
            ],
            "the one no longer watched is let go whole"
        );
        let (_, gone) = taking(&mut ready, &Watched::default());
        assert_eq!(gone.len(), 3, "the last goes as its watch ends");
        assert!(
            ready.is_empty(),
            "and nothing is held while nothing is watched"
        );
    }

    /// The place `name` as it is made now, for a watch's thread to keep.
    fn made(name: &str) -> Made {
        let inputs = Inputs::default();
        inputs.knowing(0, |known| TIDES.made(&Realm::of(&inputs, known, 0), name))
    }

    #[test]
    fn a_place_its_watch_made_first_is_kept_until_the_loop_could_see_the_watch() {
        let mut ready = Ready::of(TIDES);
        let first = ready.first("tides/dory", made("tides/dory"));
        assert_eq!(
            first.map(|moved| moved.changed.len()),
            Some(3),
            "a place nothing held is kept as its watch's thread made it, and told whole"
        );
        assert!(
            ready.first("tides/dory", made("tides/dory")).is_none(),
            "a place held already is left as it is held, and nothing is told twice"
        );
        // The loop asked what is watched before this watch was heard of.
        let (told, gone) = taking(&mut ready, &watched(&["tides/skiff"], &[]));
        assert_eq!(
            told.len(),
            3,
            "the place the loop knew of is made: {told:?}"
        );
        assert!(
            gone.is_empty(),
            "a place first made was let go by a making that hadn't heard of its watch: {gone:?}"
        );
        let (told, gone) = taking(&mut ready, &watched(&["tides/dory", "tides/skiff"], &[]));
        assert!(
            told.is_empty() && gone.is_empty(),
            "made again by the loop it reads as it did, so its watch is told nothing: {told:?}"
        );
        let (_, gone) = taking(&mut ready, &watched(&["tides/skiff"], &[]));
        assert_eq!(
            gone.len(),
            3,
            "and it goes once the loop finds it unwatched"
        );
        // A watch begins on a place still held from one that ended, the
        // loop having asked what is watched between the two.
        let (_, gone) = taking(&mut ready, &watched(&["tides/dory", "tides/skiff"], &[]));
        assert!(gone.is_empty(), "held again: {gone:?}");
        assert!(
            ready.claimed("tides/dory"),
            "a place held already has nothing for its watch's thread to make"
        );
        let (_, gone) = taking(&mut ready, &watched(&["tides/skiff"], &[]));
        assert!(
            gone.is_empty(),
            "a place a watch had just begun on was let go under it: {gone:?}"
        );
        let (_, gone) = taking(&mut ready, &watched(&["tides/skiff"], &[]));
        assert_eq!(gone.len(), 3, "its claim outlasts the one making: {gone:?}");
        // One whose watch never came to be held outlasts one making only.
        assert!(
            ready.first("tides/gull", made("tides/gull")).is_some(),
            "a place nothing holds is kept as first made"
        );
        let (_, gone) = taking(&mut ready, &watched(&["tides/skiff"], &[]));
        assert!(gone.is_empty(), "kept through the one making after");
        let (_, gone) = taking(&mut ready, &watched(&["tides/skiff"], &[]));
        assert_eq!(gone.len(), 3, "and let go at the next: {gone:?}");
    }

    #[test]
    fn a_record_watched_by_its_key_is_made_while_that_key_is() {
        let mut ready = Ready::of(TIDES);
        let keys = ["drawer:tide:dory", "drawer:tide:none", "drawer:agent:X"];
        let (told, _) = taking(&mut ready, &watched(&[], &keys));
        assert_eq!(
            told,
            ["drawer:tide:dory"],
            "only a key these make, that names something, is told"
        );
        let (_, gone) = taking(&mut ready, &Watched::default());
        assert_eq!(gone, ["drawer:tide:dory"], "and it goes once unwatched");
    }

    #[test]
    fn a_place_that_names_nothing_is_served_as_no_rows() {
        let mut ready = Ready::of(TIDES);
        let (told, gone) = taking(&mut ready, &watched(&["tides/none", "elsewhere"], &[]));
        assert!(
            told.is_empty() && gone.is_empty(),
            "a place that can't be made, or that isn't these makers', tells nothing"
        );
        assert!(
            TIDES.makes("tides/none"),
            "a place of theirs is theirs to make"
        );
        assert!(TIDES.makes("drawer:tide:dory"), "and so is a key of theirs");
        assert!(
            !TIDES.makes("elsewhere") && !TIDES.makes("drawer:agent:X"),
            "another's place or key isn't"
        );
    }

    #[test]
    fn rows_keep_their_order_as_the_place_is_made_again() {
        let mut ready = Ready::of(TIDES);
        taking(&mut ready, &watched(&["tides"], &[]));
        let orders: Vec<i64> = ready.places["tides"]
            .all()
            .filter_map(|record| record["row"]["order"].as_i64())
            .collect();
        assert_eq!(
            orders,
            [1024, 2048],
            "each row is spaced in the order shown"
        );
        let (told, gone) = taking(&mut ready, &watched(&["tides"], &[]));
        assert!(
            told.is_empty() && gone.is_empty(),
            "made again as it was, nothing is told"
        );
    }
}
