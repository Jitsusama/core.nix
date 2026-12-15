//! What is built here at once, while a round runs wider than its count.
//!
//! Where the plan sends every test of a kind, a round runs its own
//! count and as many more as other machines take at once
//! (`Plan::wide`): a test waiting on another machine costs this one
//! nothing. A run no machine took is built here after all, and on a day
//! none takes any, every run of the wider round would be. The gate
//! keeps what is built here to the round's own count, whatever its
//! width, so a day without other machines is a slower round and not a
//! machine building past what it was told it holds.

use std::sync::{Condvar, Mutex, PoisonError};

/// The builds going here now.
#[derive(Debug, Default)]
pub struct Gate {
    going: Mutex<usize>,
    freed: Condvar,
}

/// One build's place at the gate, until it is dropped.
#[derive(Debug)]
pub struct Place<'a>(&'a Gate);

impl Gate {
    /// A gate nothing has entered.
    pub const fn new() -> Self {
        Self {
            going: Mutex::new(0),
            freed: Condvar::new(),
        }
    }

    /// Wait until fewer than `most` builds go here, and take a place.
    /// A `most` of nought gates nothing: no place is taken and nothing
    /// is waited for, as where no round runs wider than its count.
    pub fn enter(&self, most: usize) -> Option<Place<'_>> {
        if most == 0 {
            return None;
        }
        let going = self.going.lock().unwrap_or_else(PoisonError::into_inner);
        let mut going = self
            .freed
            .wait_while(going, |going| *going >= most)
            .unwrap_or_else(PoisonError::into_inner);
        *going += 1;
        Some(Place(self))
    }
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        let mut going = self.0.going.lock().unwrap_or_else(PoisonError::into_inner);
        *going = going.saturating_sub(1);
        drop(going);
        self.0.freed.notify_all();
    }
}

#[cfg(test)]
mod tests;
