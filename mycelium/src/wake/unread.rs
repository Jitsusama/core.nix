//! What a fault of the moment keeps the node from reading of the
//! parks. Such a fault, as in a node out of open files, says nothing
//! of the marker it met, so its session is neither parked nor not:
//! nobody is woken by that marker for the message in hand, and the
//! log says how many were left unread, so a wake that may have been
//! missed is counted.

use std::io;

use super::Parked;

/// What a fault of the moment kept unread of the parks, so that a
/// session one of them holds may go unwoken for a message.
#[derive(Debug)]
pub(super) struct Unread {
    /// How many markers it kept shut; none where it was their folder.
    pub(super) markers: usize,
    /// The first such fault met.
    pub(super) why: io::Error,
}

impl Unread {
    /// The log's line of it, for the message `id`.
    pub(super) fn left(&self, id: &str) -> String {
        let Self { markers, why } = self;
        match markers {
            0 => format!("woke none parked for {id}, their folder unread: {why}"),
            _ => format!("left {markers} parked, their markers unread, for {id}: {why}"),
        }
    }
}

/// The parks among what each marker's read gave, with how many a
/// fault of the moment kept shut and the first such fault.
pub(super) fn told(
    read: impl IntoIterator<Item = io::Result<Option<Parked>>>,
) -> (Vec<Parked>, Option<Unread>) {
    let (mut parks, mut unread) = (Vec::new(), None::<Unread>);
    for one in read {
        match one {
            Ok(park) => parks.extend(park),
            Err(why) => match &mut unread {
                Some(unread) => unread.markers += 1,
                None => unread = Some(Unread { markers: 1, why }),
            },
        }
    }
    (parks, unread)
}

/// What a read of the parks gave, every failure taken as no park to
/// read there, as the node has read one until now: no fault of the
/// moment is told apart yet, which the cases beside this hold it to.
pub(super) fn unless_passing<T>(read: io::Result<Option<T>>) -> io::Result<Option<T>> {
    Ok(read.ok().flatten())
}
