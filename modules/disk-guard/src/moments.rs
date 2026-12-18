//! When the machine can spare the guard's routine work.

/// How much tasks stalled on one resource, in percent: some of them and
/// all of them at once over the last ten seconds, and all of them at once
/// over the last minute, which work that runs for minutes starts by, since
/// a quiet ten seconds says little of the next ten minutes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stall {
    pub some: f64,
    pub full: f64,
    pub full_minute: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pressure {
    pub io: Stall,
    pub memory: Stall,
    pub cpu: Stall,
    /// How a Mac's kernel judges its memory, since macOS keeps no stall
    /// averages to fill the rest with; none on Linux.
    pub memory_room: Option<MemoryRoom>,
}

/// The share of memory a Mac's kernel counts free, as `memory_pressure`
/// prints it, and the level it tells apps to shed memory by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryRoom {
    pub free_percent: u8,
    pub level: MemoryLevel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryLevel {
    Normal,
    Warning,
    Critical,
}

/// Where the machine's power comes from: whether it's on the charger, and
/// the system battery's charge in percent when it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Power {
    pub on_charger: bool,
    pub battery: Option<u8>,
}

/// How long after a look on the charger one off it is doubted: over a
/// few of the loop's steps, two where the guard eases (`stepping.rs`),
/// which is as long as a dock settles its
/// contract anew, and under any sleep or long pass, after which the
/// charger may be long gone.
const SETTLING: f64 = 30.0;

/// The machine's power as each look takes it, weighed against the last
/// look taken. Before any could read, a machine is taken as on the
/// charger, least in the way, as one with no supplies to read is. After
/// one has, a reading that fails says nothing new: taken as on the
/// charger, one failed look would start on a battery the routine work
/// that waits for the charger. And one look that reads the charger
/// come or gone is doubted until the next: a dock or a USB supply
/// settling its contract anew reads the charger gone for a moment,
/// which stopped a count or a deduplication under way, and a battery
/// the kernel takes away for a look reads as a machine on mains.
#[derive(Clone, Copy, Debug, Default)]
pub struct Powers {
    /// The last look gone by, and when a look last read as it does.
    taken: Option<(Power, f64)>,
    /// A look that read the charger come or gone, not yet taken.
    doubted: Option<Power>,
}

impl Powers {
    /// The power to go by at `now`, a look having `read` it or failed
    /// to. The charger's coming is doubted for one look whenever it
    /// reads, since routine work loses nothing by waiting one more; its
    /// going only within `SETTLING` of a look on it, so that the first
    /// look after a sleep or a long pass is taken as read. A look that
    /// fails takes a doubted look off the charger and never one on it.
    pub fn taking(&mut self, read: Option<Power>, now: f64) -> Power {
        let Some((taken, at)) = self.taken else {
            self.taken = read.map(|read| (read, now));
            return read.unwrap_or(Power {
                on_charger: true,
                battery: None,
            });
        };
        let Some(read) = read else {
            let gone = self.doubted.take_if(|doubted| !doubted.on_charger);
            self.taken = gone.map(|gone| (gone, now)).or(self.taken);
            return gone.unwrap_or(taken);
        };
        let fresh = (0.0..=SETTLING).contains(&(now - at));
        let changed = read.on_charger != taken.on_charger;
        if changed && self.doubted.is_none() && (read.on_charger || fresh) {
            self.doubted = Some(read);
            return taken;
        }
        self.doubted = None;
        self.taken = Some((read, now));
        read
    }
}
