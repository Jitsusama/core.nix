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

/// What a read of the parks gave, kept as a failure only where it is
/// a fault of the moment ([`passing`]), which says nothing of what it
/// met: any other failure says there is no park to read there.
pub(super) fn unless_passing<T>(read: io::Result<Option<T>>) -> io::Result<Option<T>> {
    match read {
        Err(why) if !passing(&why) => Ok(None),
        read => read,
    }
}

/// Whether a failure is a fault of the moment, which says nothing of
/// the file it met: one of the six the harness's reading of a marker
/// takes so (its `isPassingFault`), so the two judge one marker
/// alike. One fewer read as no park a marker its harness leaves
/// untold; one more, as a marker gone, counted a park that is none.
fn passing(error: &io::Error) -> bool {
    use rustix::io::Errno;
    matches!(
        Errno::from_io_error(error),
        Some(Errno::MFILE | Errno::NFILE | Errno::AGAIN | Errno::BUSY | Errno::INTR | Errno::NOMEM)
    )
}
