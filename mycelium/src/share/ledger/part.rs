//! The parts of a ledger that the ledger's copies share, a map by
//! machine whose every column is one, and the count of the ledgers
//! copied from the one kept as read.

use std::collections::BTreeMap;
use std::collections::btree_map;
use std::ops::{Deref, DerefMut, Index};
use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::Ledger;
use super::stretches::Stretches;

/// A part of a ledger: one of its maps, or one machine's column of
/// a map by machine. A copy of a ledger holds each part the ledger
/// does, the same one in memory, and a part is copied only as one of
/// its holders changes it: a word a worker says of what it holds
/// changes one column of a ledger that may be some megabytes, and
/// copies that column alone. It reads and changes as what it holds
/// does, and is written and read as that alone, so a ledger's file
/// names no part.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Part<T>(Arc<T>);

impl<T> Clone for Part<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T> Part<T> {
    /// Whether this part and `other` are one in memory, held by two
    /// ledgers, and not two that hold the same.
    pub(crate) fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> Part<T> {
    /// Each thing the part holds in turn, as what it holds gives
    /// them to a reader.
    pub fn iter<'a>(&'a self) -> <&'a T as IntoIterator>::IntoIter
    where
        &'a T: IntoIterator,
    {
        (&*self.0).into_iter()
    }
}

impl<T: Clone> Part<T> {
    /// What the part holds, as its holder's own.
    fn whole(self) -> T {
        Arc::unwrap_or_clone(self.0)
    }
}

impl<V> From<BTreeMap<String, V>> for Part<Stretches<V>> {
    fn from(held: BTreeMap<String, V>) -> Self {
        Self(Arc::new(held.into()))
    }
}

impl<V: Clone> Part<Stretches<V>> {
    /// Keeps what `keep` answers for, and answers whether any went:
    /// a part that keeps all it holds is copied by nothing.
    pub fn keep_only(&mut self, mut keep: impl FnMut(&String, &V) -> bool) -> bool {
        if self.0.iter().all(|(key, held)| keep(key, held)) {
            return false;
        }
        self.retain(|key, held| keep(key, held));
        true
    }
}

impl<T> Deref for Part<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: Clone> DerefMut for Part<T> {
    fn deref_mut(&mut self) -> &mut T {
        Arc::make_mut(&mut self.0)
    }
}

impl<T> From<T> for Part<T> {
    fn from(held: T) -> Self {
        Self(Arc::new(held))
    }
}

impl<T: Serialize> Serialize for Part<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        T::serialize(&self.0, serializer)
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Part<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::from)
    }
}

impl<T: Clone + IntoIterator> IntoIterator for Part<T> {
    type Item = T::Item;
    type IntoIter = T::IntoIter;

    fn into_iter(self) -> T::IntoIter {
        self.whole().into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Part<T>
where
    &'a T: IntoIterator,
{
    type Item = <&'a T as IntoIterator>::Item;
    type IntoIter = <&'a T as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// One machine's column of a map by machine: what it holds, by key,
/// in stretches, so a word of one file copies one stretch of it.
pub type Column<V> = Stretches<V>;

/// A map of a ledger by machine, each machine's column a part of
/// its own: it reads and changes as a map of maps does, and is
/// written and read as one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Columns<V>(Part<BTreeMap<String, Part<Column<V>>>>);

impl<V> Default for Columns<V> {
    fn default() -> Self {
        Self(Part::from(BTreeMap::new()))
    }
}

/// A machine's name and its column, as a walk of the map hands them.
type Named<'a, V> = (&'a String, &'a Column<V>);

/// A machine's name and its column as a part, as the map keeps them.
type Kept<'a, V> = (&'a String, &'a Part<Column<V>>);

/// A machine's name and its column, of the two as the map keeps them.
fn named<V>((machine, column): Kept<'_, V>) -> Named<'_, V> {
    (machine, &**column)
}

impl<V> Columns<V> {
    /// The column of `machine`, where it has one.
    #[must_use]
    pub fn get(&self, machine: &str) -> Option<&Column<V>> {
        self.0.get(machine).map(Deref::deref)
    }

    /// Whether `machine` has a column.
    #[must_use]
    pub fn contains_key(&self, machine: &str) -> bool {
        self.0.contains_key(machine)
    }

    /// The machines that have a column, in their names' order.
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.0.keys()
    }

    /// Each machine's column, in the machines' order.
    pub fn values(&self) -> impl Iterator<Item = &Column<V>> {
        self.0.values().map(Deref::deref)
    }

    /// Each machine with its column, in the machines' order.
    pub fn iter(&self) -> <&Self as IntoIterator>::IntoIter {
        self.into_iter()
    }

    /// Whether no machine has a column.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// How many machines have a column.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether this map and `other` are one in memory, held by two
    /// ledgers, and not two that hold the same.
    pub(crate) fn same(&self, other: &Self) -> bool {
        self.0.same(&other.0)
    }

    /// Whether `machine`'s column here and in `other` are one in
    /// memory.
    pub(crate) fn same_column(&self, other: &Self, machine: &str) -> bool {
        let (ours, theirs) = (self.0.get(machine), other.0.get(machine));
        ours.zip(theirs)
            .is_some_and(|(ours, theirs)| ours.same(theirs))
    }
}

impl<V: Clone> Columns<V> {
    /// The column of `machine`, to change, where it has one.
    pub fn get_mut(&mut self, machine: &str) -> Option<&mut Column<V>> {
        self.0.get_mut(machine).map(DerefMut::deref_mut)
    }

    /// Gives `machine` the column `column`, and answers the one it
    /// had.
    pub fn insert(&mut self, machine: String, column: impl Into<Column<V>>) -> Option<Column<V>> {
        let column = Part(Arc::new(column.into()));
        self.0.insert(machine, column).map(Part::whole)
    }

    /// Takes `machine`'s column away, and answers it.
    pub fn remove(&mut self, machine: &str) -> Option<Column<V>> {
        self.0.remove(machine).map(Part::whole)
    }

    /// The place of `machine`'s column, to fill where it has none.
    pub fn entry(&mut self, machine: String) -> Place<'_, V> {
        Place(self.0.entry(machine))
    }

    /// Keeps the columns `keep` answers for.
    pub fn retain(&mut self, mut keep: impl FnMut(&String, &Column<V>) -> bool) {
        self.0.retain(|machine, column| keep(machine, column));
    }

    /// Keeps of each machine's column what `keep` answers for, and
    /// answers whether any went: a column that keeps all it holds is
    /// copied by nothing.
    pub fn keep_only_in_each(&mut self, mut keep: impl FnMut(&String, &V) -> bool) -> bool {
        let mut all = |column: &Column<V>| column.iter().all(|(key, held)| keep(key, held));
        let named = self.0.iter().filter(|(_, column)| !all(column));
        let losing: Vec<String> = named.map(|(machine, _)| machine.clone()).collect();
        for machine in &losing {
            if let Some(column) = self.get_mut(machine) {
                column.retain(|key, held| keep(key, held));
            }
        }
        !losing.is_empty()
    }

    /// Takes `key` from each machine's column that holds it, and
    /// answers what each held under it: a column that doesn't hold
    /// it is copied by nothing.
    pub fn take_from_each(&mut self, key: &str) -> Vec<V> {
        let named = self.0.iter().filter(|(_, column)| column.contains_key(key));
        let holding: Vec<String> = named.map(|(machine, _)| machine.clone()).collect();
        let taken = holding
            .iter()
            .filter_map(|machine| self.get_mut(machine)?.remove(key));
        taken.collect()
    }

    /// Takes every column away.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// The place of one machine's column in a map by machine.
pub struct Place<'a, V>(btree_map::Entry<'a, String, Part<Column<V>>>);

impl<'a, V: Clone> Place<'a, V> {
    /// The machine's column, an empty one where it had none.
    pub fn or_default(self) -> &'a mut Column<V> {
        self.0.or_default()
    }
}

impl<V> Index<&str> for Columns<V> {
    type Output = Column<V>;

    fn index(&self, machine: &str) -> &Column<V> {
        &self.0[machine]
    }
}

impl<'a, V> IntoIterator for &'a Columns<V> {
    type Item = Named<'a, V>;
    type IntoIter = std::iter::Map<
        btree_map::Iter<'a, String, Part<Column<V>>>,
        fn(Kept<'a, V>) -> Named<'a, V>,
    >;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter().map(named as fn(Kept<'a, V>) -> Named<'a, V>)
    }
}

impl<V, C: Into<Column<V>>> From<BTreeMap<String, C>> for Columns<V> {
    fn from(by_machine: BTreeMap<String, C>) -> Self {
        let parts = by_machine.into_iter();
        let parts = parts.map(|(machine, column)| (machine, Part(Arc::new(column.into()))));
        Self(Part(Arc::new(parts.collect())))
    }
}

#[cfg(test)]
thread_local! {
    /// How many ledgers this thread has copied from the one kept as
    /// read, so a test can tell a ledger shared from one copied.
    static COPIED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many ledgers this thread has copied from the one kept as
/// read.
#[cfg(test)]
#[must_use]
pub fn copied_here() -> usize {
    COPIED.with(std::cell::Cell::get)
}

/// A copy of `ledger`, the one kept as read.
pub(super) fn copy_of(ledger: &Ledger) -> Ledger {
    #[cfg(test)]
    COPIED.with(|copied| copied.set(copied.get() + 1));
    ledger.clone()
}
