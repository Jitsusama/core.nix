//! Quests' rows, made ready for the launcher, so the launcher holds and
//! sorts nothing of Quests (Joel, 2026-11-10: "the daemons need to be the
//! data layer, and they need to serve the launcher"). The daemon follows
//! the mycelium node's open and ended quests and its sessions, and makes
//! every row from them:
//!
//! - [`quest`]: what one quest's record says, as Quests reads it.
//! - [`order`]: Quests' one order, open before ended, by priority and
//!   rank, then the newest, then A to Z with numbers as numbers.
//! - [`holder`]: the session holding each quest, running before parked.
//! - [`stands`]: where a quest stands, as its session's presence and its
//!   own record say: what it is for, what it waits on, does now and landed.
//! - [`parts`]: the open quests under a quest and those its cell asked
//!   for, which its row lists, those held up first, and how many ended.
//! - [`changes`]: how many of the changes a quest proposed are merged,
//!   and how far those came against the machines Joel works at.
//! - [`served`]: each quest's row in the launcher's form, and the summary,
//!   the open quests' served and the ended ones' made beside them.
//! - [`search`]: what's typed found among every quest, open and ended.
//! - [`folders`]: the repositories the open quests work in, where Start
//!   New Work's words can be said.
//! - [`moved`]: what moved for each open quest since Joel last looked,
//!   from the asks file, for Now's What Moved to say.
//! - [`making`]: all of it held as it's heard, and the records served
//!   made again only by what moved in what they read.
//! - [`words`]: Quests' words, as the launcher's vocabulary says them.

pub mod changes;
pub mod folders;
pub mod holder;
pub mod making;
pub mod moved;
pub mod order;
pub mod parts;
pub mod quest;
pub mod search;
pub mod served;
pub mod stands;
pub mod words;
