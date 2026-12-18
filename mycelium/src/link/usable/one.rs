//! One copy of what the links of a node keep alike. A node's links
//! to its workers hold back nearly the same messages, and a copy to
//! each link of every id and of what each message names is as many
//! copies as links. What is kept here is held once by every
//! link on this thread that keeps its like, and let go as the last
//! of them lets it go, so nothing stays for a link that is gone.

use std::borrow::Borrow;
use std::cell::RefCell;
use std::collections::HashSet;
use std::hash::Hash;
use std::ops::Deref;
use std::sync::Arc;
use std::thread::LocalKey;

/// A kind of value the links of a node keep one copy of. None holds
/// a [`One`] of its own kind: its copy is let go while the thread's
/// copies are in hand.
pub(in crate::link) trait Alike: Hash + Eq + 'static {
    /// Where a thread keeps the copies of this kind its links share.
    /// A node's links share one thread, so they share these.
    fn copies() -> &'static LocalKey<RefCell<HashSet<Arc<Self>>>>;
}

thread_local! {
    /// The words this thread's links keep: the ids of the messages
    /// they hold back, and the addresses those answer.
    static WORDS: RefCell<HashSet<Arc<str>>> = RefCell::new(HashSet::new());
}

impl Alike for str {
    fn copies() -> &'static LocalKey<RefCell<HashSet<Arc<Self>>>> {
        &WORDS
    }
}

/// A value a link keeps: the copy this thread's links share of it
/// ([`Self::of`], [`Self::shared`]), or one of its own that no link
/// keeps ([`Self::alone`]). It reads, orders and hashes as the
/// value does, so a map keyed by it is asked by the value.
#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(in crate::link) struct One<T: Alike + ?Sized>(Arc<T>);

impl<T: Alike + ?Sized> One<T> {
    /// `value` as a copy of its own, which no link keeps: what a
    /// message is judged by is made so, and most are never held.
    pub(in crate::link) fn alone(value: T) -> Self
    where
        T: Sized,
    {
        Self(Arc::new(value))
    }

    /// The copy this thread's links share of `value`: the one a
    /// link keeps where one does, and `value` itself, kept from
    /// here on, where none does.
    pub(in crate::link) fn of<V: Borrow<T> + Into<Arc<T>>>(value: V) -> Self {
        T::copies().with_borrow_mut(|copies| {
            let like: &T = value.borrow();
            if let Some(kept) = copies.get(like) {
                return Self(Arc::clone(kept));
            }
            let kept: Arc<T> = value.into();
            copies.insert(Arc::clone(&kept));
            Self(kept)
        })
    }

    /// This, as the copy this thread's links share of its like: the
    /// one a link keeps where one does, and this itself, kept from
    /// here on, where none does.
    pub(in crate::link) fn shared(self) -> Self {
        let kept = T::copies().with_borrow_mut(|copies| {
            let kept = copies.get(&*self.0).cloned();
            if kept.is_none() {
                copies.insert(Arc::clone(&self.0));
            }
            kept
        });
        // This is let go of here, once the copies are out of hand:
        // letting one go takes them in hand.
        kept.map_or(self, Self)
    }

    /// How many copies of this kind the thread's links share now.
    #[cfg(test)]
    fn shared_now() -> usize {
        T::copies().with_borrow(HashSet::len)
    }
}

impl<T: Alike + ?Sized> Drop for One<T> {
    /// Lets the shared copy go with the last link that keeps it:
    /// two hold it then, this and the thread's copies.
    fn drop(&mut self) {
        if Arc::strong_count(&self.0) != 2 {
            return;
        }
        // A thread that is ending may have let its copies go ahead
        // of this, and they went with it: nothing is left to mend.
        let _ = T::copies().try_with(|copies| {
            let mut copies = copies.borrow_mut();
            let kept = copies.get(&*self.0);
            if kept.is_some_and(|kept| Arc::ptr_eq(kept, &self.0)) {
                copies.remove(&*self.0);
            }
        });
    }
}

impl<T: Alike + ?Sized> Clone for One<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T: Alike + ?Sized> Deref for One<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: Alike + ?Sized> Borrow<T> for One<T> {
    fn borrow(&self) -> &T {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::One;

    /// The id of the `n`th word TIDE01 said.
    fn word(n: usize) -> String {
        format!("1797000000000-TIDE01-1-{n:05x}")
    }

    // A measure of a node with 41 links: each link held back the
    // same hour of messages and kept a copy of its own of every
    // id, so the node held each 41 times.
    #[test]
    fn links_that_keep_the_same_word_keep_one_copy_of_it() {
        let (kestrel, osprey) = (One::<str>::of(word(1)), One::<str>::of(word(1).as_str()));
        assert_eq!(
            (&*kestrel, kestrel.as_ptr()),
            (word(1).as_str(), osprey.as_ptr()),
            "two that keep one word read it, and hold the one copy of it"
        );
        let other = One::<str>::of(word(2));
        assert_ne!(
            other.as_ptr(),
            kestrel.as_ptr(),
            "and another word is a copy of its own"
        );
    }

    // The same measure: a link holds a message back for an hour, on
    // a machine that hears 25,000 a day, so a copy kept past the
    // last link that holds it would be kept for good.
    #[test]
    fn a_copy_is_let_go_as_the_last_link_that_keeps_it_lets_it_go() {
        let before = One::<str>::shared_now();
        let kestrel = One::<str>::of(word(3));
        let osprey = One::<str>::of(word(3));
        assert_eq!(
            One::<str>::shared_now(),
            before + 1,
            "two links that keep one word have the thread keep one copy"
        );
        drop(kestrel);
        assert_eq!(
            One::<str>::shared_now(),
            before + 1,
            "which stays while one of them keeps it"
        );
        drop(osprey.clone());
        drop(osprey);
        assert_eq!(
            One::<str>::shared_now(),
            before,
            "and goes with the last of them"
        );
    }
}
