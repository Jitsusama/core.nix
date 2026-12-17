//! The watch of the queue's record that says what a session started
//! on this machine would lack, which has each link of the node say
//! its machine anew the moment what the record says of that moves.
//!
//! A stand-in, so the cases of it build on the code they are red
//! against: it watches nothing and sums everything alike. The
//! change that follows replaces each part.

use super::starts::Asks;
use crate::facts::Sources;

/// The sum of what a room says a session started there would lack:
/// `lacks`, its names, and `unsaid`, why it says none.
#[must_use]
pub fn sum_of(lacks: Option<&[String]>, unsaid: Option<&str>) -> u64 {
    let _ = (lacks, unsaid);
    0
}

/// Watches the queue's record that speaks for the room `sources`
/// name, waking the links `asks` knows as what it says is lacked
/// moves.
pub async fn keep(sources: Sources, asks: Asks) {
    drop((sources, asks));
}
