//! A ledger's map by file, held in stretches that its copies share.
//!
//! A ledger is read as it stood: the one kept as read stands beside
//! the one its holder changes, so a map changed is copied. A hypha
//! of some thousands of files changes one key of such a map for each
//! file that crosses, and a map copied whole for each made a file
//! cost more the more files the hypha held. Held in stretches, a change
//! copies the one stretch that holds its key, a copy of the map is a
//! copy of its stretches' places, and two maps are told apart by the
//! stretches they don't both hold.
//!
//! A stretch holds each key, and what the key holds, by its place in
//! memory: a ledger says most of its keys more than once, a file's
//! under each machine and worker that holds the file, and most of
//! what those hold of a file they hold alike. So the maps of a ledger
//! read hold a key they share once and what they hold alike under it
//! once ([`alike`]), and a stretch copied copies the places of its
//! keys and of what they hold, and none of either. What a key holds
//! is copied as one map changes it, for that map alone.

use std::collections::{BTreeMap, HashSet, btree_map};
use std::fmt;
use std::iter::{FlatMap, Map};
use std::ops::{Index, RangeFrom};
use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

mod alike;
mod key;

use key::Key;

/// The most keys one stretch holds: one past it is split in two.
pub(crate) const MOST: usize = 128;

/// How many keys a stretch is given as a map is laid in stretches whole,
/// so each can grow before it splits.
const LAID: usize = MOST / 2;

/// A stretch under this many keys joins the stretch beside it, where
/// the two together stay under [`LAID`].
const FEW: usize = MOST / 8;

/// One stretch: keys that follow one another in the map, in their
/// order, with what each holds, each by its place in memory.
type Stretch<V> = BTreeMap<Key, Arc<V>>;

/// A map by key, in the keys' order, held as stretches: it reads and
/// changes as a `BTreeMap` does, by the same names, and is written
/// and read as one. No stretch is empty, each key of a stretch sorts
/// before each of the next, and none holds more than [`MOST`].
pub struct Stretches<V>(Vec<Arc<Stretch<V>>>);

#[cfg(test)]
thread_local! {
    /// How many keys this thread has copied with their stretches, so a
    /// test can tell a change that copied one stretch from one that
    /// copied the map.
    static COPIED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many keys this thread has copied with their stretches.
#[cfg(test)]
pub(crate) fn copied_keys_here() -> usize {
    COPIED.with(std::cell::Cell::get)
}

/// The stretch at `stretch`, to change: copied where another map holds
/// it too, as the places of its keys and of what they hold.
fn own<V>(stretch: &mut Arc<Stretch<V>>) -> &mut Stretch<V> {
    #[cfg(test)]
    if Arc::strong_count(stretch) > 1 {
        COPIED.with(|copied| copied.set(copied.get() + stretch.len()));
    }
    Arc::make_mut(stretch)
}

/// A key's words and what it holds, of the two as a stretch holds
/// them.
fn said<'a, V>((key, held): (&'a Key, &'a Arc<V>)) -> (&'a String, &'a V) {
    (key.name(), held.as_ref())
}

/// [`said`], as a walk of a stretch names it.
type Said<'a, V> = fn((&'a Key, &'a Arc<V>)) -> (&'a String, &'a V);

/// A walk of one stretch: each key with what it holds, in order.
type Walked<'a, V> = Map<btree_map::Iter<'a, Key, Arc<V>>, Said<'a, V>>;

impl<V> Stretches<V> {
    /// A map that holds nothing.
    #[must_use]
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// How many keys the map holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.iter().map(|stretch| stretch.len()).sum()
    }

    /// Whether the map holds nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Which stretch holds `key`, or would: the last whose first key
    /// sorts at or before it, or the first stretch.
    fn place(&self, key: &str) -> usize {
        let before = |stretch: &Arc<Stretch<V>>| {
            let first = stretch.first_key_value();
            first.is_some_and(|(first, _)| first.name().as_str() <= key)
        };
        self.0.partition_point(before).saturating_sub(1)
    }

    /// What the map holds under `key`.
    #[must_use]
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        Q: AsRef<str> + ?Sized,
    {
        let key = key.as_ref();
        self.0.get(self.place(key))?.get(key).map(Arc::as_ref)
    }

    /// Whether the map holds `key`.
    #[must_use]
    pub fn contains_key<Q>(&self, key: &Q) -> bool
    where
        Q: AsRef<str> + ?Sized,
    {
        self.get(key).is_some()
    }

    /// Each key with what it holds, in the keys' order.
    pub fn iter(&self) -> Iter<'_, V> {
        self.0.iter().flat_map(walk as Walk<'_, V>)
    }

    /// Each key, in order.
    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &String> {
        let stretches = self.0.iter();
        stretches.flat_map(|stretch| stretch.keys().map(Key::name))
    }

    /// What each key holds, in the keys' order.
    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> {
        let stretches = self.0.iter();
        stretches.flat_map(|stretch| stretch.values().map(Arc::as_ref))
    }

    /// Each key from `from`'s start on with what it holds, in order.
    pub fn range(&self, from: RangeFrom<String>) -> impl Iterator<Item = (&String, &V)> {
        let at = self.place(&from.start);
        let from = Key::from(from.start)..;
        let (first, rest) = (self.0.get(at), self.0.iter().skip(at + 1));
        let first = first
            .into_iter()
            .flat_map(move |stretch| stretch.range(from.clone()).map(said as Said<'_, V>));
        first.chain(rest.flat_map(walk as Walk<'_, V>))
    }

    /// The first key and what it holds.
    #[must_use]
    pub fn first_key_value(&self) -> Option<(&String, &V)> {
        self.0.first()?.first_key_value().map(said)
    }

    /// The last key and what it holds.
    #[must_use]
    pub fn last_key_value(&self) -> Option<(&String, &V)> {
        self.0.last()?.last_key_value().map(said)
    }

    /// Takes everything the map holds away.
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// How many stretches hold the map.
    #[cfg(test)]
    pub(crate) fn stretches(&self) -> usize {
        self.0.len()
    }

    /// The most keys any one stretch holds.
    #[cfg(test)]
    pub(crate) fn largest(&self) -> usize {
        self.0
            .iter()
            .map(|stretch| stretch.len())
            .max()
            .unwrap_or(0)
    }

    /// The stretches of this map that `other` doesn't hold too, each
    /// key of them with what it holds, in order. A stretch two maps
    /// both hold is one in memory, and holds the same in each: so
    /// what differs between two maps lies in the stretches they don't
    /// both hold.
    pub(crate) fn apart<'a>(
        &'a self,
        other: &Self,
    ) -> impl Iterator<Item = (&'a String, &'a V)> + use<'a, V> {
        let place = |stretch: &Arc<Stretch<V>>| Arc::as_ptr(stretch).addr();
        let held: HashSet<usize> = other.0.iter().map(place).collect();
        let own = self.0.iter();
        let own = own.filter(move |stretch| !held.contains(&place(stretch)));
        own.flat_map(walk as Walk<'_, V>)
    }

    /// Holds `held` under `key`, the key's words made a key only where
    /// the map held none of them, and answers what the key held.
    fn put(&mut self, key: impl AsRef<str> + Into<Key>, held: Arc<V>) -> Option<Arc<V>> {
        let at = self.place(key.as_ref());
        let Some(stretch) = self.0.get_mut(at) else {
            self.0.push(Arc::new(Stretch::from([(key.into(), held)])));
            return None;
        };
        let stretch = own(stretch);
        if let Some(was) = stretch.get_mut(key.as_ref()) {
            return Some(std::mem::replace(was, held));
        }
        stretch.insert(key.into(), held);
        self.split(at, MOST);
        None
    }

    /// Splits the stretch at `at` in two where it holds more than
    /// `most` keys.
    fn split(&mut self, at: usize, most: usize) {
        let Some(stretch) = self.0.get_mut(at).filter(|stretch| stretch.len() > most) else {
            return;
        };
        let Some(middle) = stretch.keys().nth(stretch.len() / 2).cloned() else {
            return;
        };
        let upper = own(stretch).split_off(&middle);
        self.0.insert(at + 1, Arc::new(upper));
    }

    /// Lets the stretch at `at` go where it is empty, and joins it to
    /// the stretch before it where it holds few keys and the two
    /// together can still grow.
    fn tidy(&mut self, at: usize) {
        let Some(len) = self.0.get(at).map(|stretch| stretch.len()) else {
            return;
        };
        if len == 0 {
            self.0.remove(at);
            return;
        }
        let before = at.checked_sub(1).and_then(|before| self.0.get(before));
        if len >= FEW || before.is_none_or(|before| before.len() + len > LAID) {
            return;
        }
        let mut few = Arc::unwrap_or_clone(self.0.remove(at));
        if let Some(before) = self.0.get_mut(at - 1) {
            own(before).append(&mut few);
        }
    }
}

impl<V: Clone> Stretches<V> {
    /// What the map holds under `key`, to change: copied where another
    /// map holds it too.
    pub fn get_mut<Q>(&mut self, key: &Q) -> Option<&mut V>
    where
        Q: AsRef<str> + ?Sized,
    {
        let key = key.as_ref();
        let at = self.place(key);
        let stretch = self
            .0
            .get_mut(at)
            .filter(|stretch| stretch.contains_key(key))?;
        own(stretch).get_mut(key).map(Arc::make_mut)
    }

    /// Holds `held` under `key`, and answers what the key held.
    pub fn insert(&mut self, key: String, held: V) -> Option<V> {
        self.put(key, Arc::new(held)).map(Arc::unwrap_or_clone)
    }

    /// Takes `key` away, and answers what it held.
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        Q: AsRef<str> + ?Sized,
    {
        let key = key.as_ref();
        let at = self.place(key);
        let stretch = self
            .0
            .get_mut(at)
            .filter(|stretch| stretch.contains_key(key))?;
        let was = own(stretch).remove(key);
        self.tidy(at);
        was.map(Arc::unwrap_or_clone)
    }

    /// The place of `key`, to fill where it holds nothing.
    pub fn entry(&mut self, key: String) -> Slot<'_, V> {
        Slot { map: self, key }
    }

    /// Keeps what `keep` answers for, asked once of each key: a
    /// stretch that keeps all it holds is copied by nothing.
    pub fn retain(&mut self, mut keep: impl FnMut(&String, &V) -> bool) {
        for stretch in &mut self.0 {
            let gone = stretch.iter().filter(|(key, held)| !keep(key.name(), held));
            let gone: Vec<Key> = gone.map(|(key, _)| key.clone()).collect();
            if !gone.is_empty() {
                let stretch = own(stretch);
                for key in &gone {
                    stretch.remove(key);
                }
            }
        }
        self.0.retain(|stretch| !stretch.is_empty());
    }

    /// What each key holds, to change, in the keys' order.
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut V> {
        self.0
            .iter_mut()
            .flat_map(|stretch| own(stretch).values_mut().map(Arc::make_mut))
    }
}

/// The place of one key in a map in stretches.
pub struct Slot<'a, V> {
    map: &'a mut Stretches<V>,
    key: String,
}

impl<'a, V: Clone> Slot<'a, V> {
    /// What the key holds, `held`'s answer where it held nothing.
    pub fn or_insert_with(self, held: impl FnOnce() -> V) -> &'a mut V {
        let Self { map, key } = self;
        if map.0.is_empty() {
            map.0.push(Arc::default());
        }
        // A full stretch is split before the key goes in, so the stretch
        // that takes it stays within its bound.
        if !map.contains_key(&key) {
            map.split(map.place(&key), MOST - 1);
        }
        // The map holds a stretch, and a key's place is one of them.
        let at = map.place(&key).min(map.0.len() - 1);
        let slot = own(&mut map.0[at]).entry(Key::from(key));
        Arc::make_mut(slot.or_insert_with(|| Arc::new(held())))
    }

    /// What the key holds, `held` where it held nothing.
    pub fn or_insert(self, held: V) -> &'a mut V {
        self.or_insert_with(|| held)
    }

    /// What the key holds, its kind's default where it held nothing.
    pub fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        self.or_insert_with(V::default)
    }
}

/// One stretch's keys with what they hold, in order.
fn walk<V>(stretch: &Arc<Stretch<V>>) -> Walked<'_, V> {
    stretch.iter().map(said as Said<'_, V>)
}

/// [`walk`], as a walk of the stretches names it.
type Walk<'a, V> = fn(&'a Arc<Stretch<V>>) -> Walked<'a, V>;

/// A walk of a map in stretches: each key with what it holds, in order.
pub type Iter<'a, V> = FlatMap<std::slice::Iter<'a, Arc<Stretch<V>>>, Walked<'a, V>, Walk<'a, V>>;

/// A key's words and what it held, of the two as a stretch held them.
fn taken<V: Clone>((key, held): (Key, Arc<V>)) -> (String, V) {
    (key.into_name(), Arc::unwrap_or_clone(held))
}

/// [`taken`], as a walk of a stretch taken whole names it.
type Taken<V> = fn((Key, Arc<V>)) -> (String, V);

/// A walk of one stretch taken whole: each key with what it held.
type Emptied<V> = Map<btree_map::IntoIter<Key, Arc<V>>, Taken<V>>;

/// One stretch's keys with what they held, the stretch taken whole.
fn whole<V: Clone>(stretch: Arc<Stretch<V>>) -> Emptied<V> {
    let stretch = Arc::unwrap_or_clone(stretch).into_iter();
    stretch.map(taken as Taken<V>)
}

/// [`whole`], as a walk of the stretches names it.
type Whole<V> = fn(Arc<Stretch<V>>) -> Emptied<V>;

/// A walk of a map in stretches taken whole: each key with what it
/// held, in order.
pub type IntoIter<V> = FlatMap<std::vec::IntoIter<Arc<Stretch<V>>>, Emptied<V>, Whole<V>>;

impl<V> Default for Stretches<V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V> Clone for Stretches<V> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<V: fmt::Debug> fmt::Debug for Stretches<V> {
    fn fmt(&self, shown: &mut fmt::Formatter<'_>) -> fmt::Result {
        shown.debug_map().entries(self.iter()).finish()
    }
}

impl<V: PartialEq> PartialEq for Stretches<V> {
    fn eq(&self, other: &Self) -> bool {
        self.apart(other).eq(other.apart(self))
    }
}

impl<V: Eq> Eq for Stretches<V> {}

impl<V: PartialEq> PartialEq<BTreeMap<String, V>> for Stretches<V> {
    fn eq(&self, other: &BTreeMap<String, V>) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

impl<V: Clone> From<&Stretches<V>> for BTreeMap<String, V> {
    fn from(held: &Stretches<V>) -> Self {
        let held = held.iter();
        held.map(|(key, held)| (key.clone(), held.clone()))
            .collect()
    }
}

impl<V: Clone> From<Stretches<V>> for BTreeMap<String, V> {
    fn from(held: Stretches<V>) -> Self {
        held.into_iter().collect()
    }
}

impl<V, Q> Index<&Q> for Stretches<V>
where
    Q: AsRef<str> + ?Sized,
{
    type Output = V;

    fn index(&self, key: &Q) -> &V {
        self.get(key).expect("no entry found for key")
    }
}

/// A map by key that answers what one key holds, whether it is one
/// map or one in stretches: what a reader that asks only that takes.
pub trait ByKey<V> {
    /// What the map holds under `key`.
    fn under(&self, key: &str) -> Option<&V>;
}

impl<V> ByKey<V> for BTreeMap<String, V> {
    fn under(&self, key: &str) -> Option<&V> {
        self.get(key)
    }
}

impl<V> ByKey<V> for Stretches<V> {
    fn under(&self, key: &str) -> Option<&V> {
        self.get(key)
    }
}

impl<V> From<BTreeMap<String, V>> for Stretches<V> {
    fn from(whole: BTreeMap<String, V>) -> Self {
        let mut stretches = Vec::with_capacity(whole.len() / LAID + 1);
        let whole = whole.into_iter();
        let mut whole = whole.map(|(key, held)| (Key::from(key), Arc::new(held)));
        loop {
            // A stretch made of its keys at once holds them closer
            // than one given them a key at a time.
            let stretch: Stretch<V> = whole.by_ref().take(LAID).collect();
            if stretch.is_empty() {
                break;
            }
            stretches.push(Arc::new(stretch));
        }
        Self(stretches)
    }
}

impl<V, const N: usize> From<[(String, V); N]> for Stretches<V> {
    fn from(held: [(String, V); N]) -> Self {
        BTreeMap::from(held).into()
    }
}

impl<V> FromIterator<(String, V)> for Stretches<V> {
    fn from_iter<I: IntoIterator<Item = (String, V)>>(held: I) -> Self {
        held.into_iter().collect::<BTreeMap<_, _>>().into()
    }
}

impl<V: Clone> Extend<(String, V)> for Stretches<V> {
    fn extend<I: IntoIterator<Item = (String, V)>>(&mut self, held: I) {
        for (key, held) in held {
            self.insert(key, held);
        }
    }
}

impl<'a, V> IntoIterator for &'a Stretches<V> {
    type Item = (&'a String, &'a V);
    type IntoIter = Iter<'a, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<V: Clone> IntoIterator for Stretches<V> {
    type Item = (String, V);
    type IntoIter = IntoIter<V>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter().flat_map(whole as Whole<V>)
    }
}

impl<V: Serialize> Serialize for Stretches<V> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.iter())
    }
}

impl<'de, V: Deserialize<'de>> Deserialize<'de> for Stretches<V> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        BTreeMap::<String, V>::deserialize(deserializer).map(Self::from)
    }
}
