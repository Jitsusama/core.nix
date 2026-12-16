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

/// The machine's power as each look takes it: what the look read, or
/// what the last look taken did. Before any could read, a machine is
/// taken as on the charger, least in the way, as one with no supplies
/// to read is. After one has, a reading that fails says nothing new:
/// taken as on the charger, one failed look would start on a battery
/// the routine work that waits for the charger. And the first look off
/// the charger after one on it is not yet taken, since a dock or a USB
/// supply settling its contract anew reads so for a moment, and a count
/// or a deduplication under way would be stopped by it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Powers {
    taken: Option<Power>,
    /// Whether the last look read the charger gone and wasn't taken.
    gone: bool,
}

impl Powers {
    /// The power to go by, a look having `read` it or failed to.
    pub fn taking(&mut self, read: Option<Power>) -> Power {
        let on_mains = Power {
            on_charger: true,
            battery: None,
        };
        let Some(read) = read else {
            return self.taken.unwrap_or(on_mains);
        };
        if let Some(taken) = self.taken
            && taken.on_charger
            && !read.on_charger
            && !self.gone
        {
            self.gone = true;
            return taken;
        }
        self.gone = false;
        self.taken = Some(read);
        read
    }
}
