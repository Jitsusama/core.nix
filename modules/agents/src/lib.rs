//! Agents' rows, made ready for the launcher, so the launcher holds none
//! of their data (Joel, 2026-11-10: "the daemons need to be the data
//! layer, and they need to serve the launcher"). What the launcher's
//! SessionRow.js worked out in its JavaScript is worked out here once,
//! as each session changes, and the launcher shows what it's given.
//!
//! - `standing`: how a session stands, its acts and what Return does,
//!   and the one rule of how a cell stands for the mycelium's places.
//! - `tree`: sessions laid under their orchestrators, the waiting folded.
//! - `figures`: what a row says at its right, and its drawer's figures.
//! - `drawer`: what a session's drawer says, first what matters most.
//! - `clock`: times as a drawer sends them, and a moment's date.
//! - `said`: the launcher's own words for all of it.
//! - `row`: a session's row, and every row laid out, folds and all.
//! - `shape`: the shape each orchestration's row wears, as the map draws it.
//! - `served`: every record served by key, and only what moved sent.
//! - `spacing`: each row's `order`, so a row moving changes few others.
//! - `session`: a session as the node tells of it, and their order.
//! - `mission`: what a session is for, as its record's mission says it.
//! - `address`: an address's shape, held before a name is matched or sent.
//! - `joels`: what of a session's is truly Joel's, by its want's kind.
//! - `file`: files another program writes whole, heard as each lands.
//! - `inputs`: what every source last said, and every record made of it.
//! - `sources`: each source followed on its own thread, heard in one loop.
//! - `makings`: what making the rows takes of its thread, said each hour.
//! - `floor`: the least time between makings that only the fleet asks.
//! - `turns`: what each turn heard and what called for each making,
//!   said for every minute the loop took a hundredth of its thread.
//! - `acts`: a session's acts, done by asking the node as the shell asks.
//! - `sprout`: Start New Work, asked of the node as the shell asks.
//! - `places`: where Start New Work can begin, as the node lists them.
//! - `offers`: whether it can begin in the cloud, as the node's providers say.
//! - `asker`: whether the shell asked, for what only it may ask.
//! - `peered`: the asks answered by the connection each came on.
//! - `by_page`: a page's words, said to the node as pressed on a page.
//! - `reopen`: the sessions there are to reopen, and what Joel said of them.
//! - `returning`: what this machine's node says of bringing each back
//!   after a boot, laid on its record to reopen.
//! - `shut`: the sessions elsewhere whose window here shut under them,
//!   kept to be offered again.
//! - `recent`: the sessions closed this boot that Recent lists.
//! - `landed`: what the sessions landed, and what of it Joel has read.
//! - `seen`: the landings seen in a presence, kept past the five it holds.
//! - `read`: the ask that says he read landings, taken from the launcher alone.
//! - `withdrawn`: the landings a session says it withdrew, each its own.
//! - `closed`: the closed orchestrators, and what reopening each needs.
//! - `closed_row`: what a closed orchestrator's row says, its folder gone too.
//! - `answered`: the sessions' answers to Joel's talks he hasn't read.
//! - `talks`: Joel's talks with each session, the newest of each folded.
//! - `windows`: which kitty pane and window each session here is in.
//! - `cells`: which live session each cell is now, for a look to go to.
//! - `arrangement`: where each session's window sat, kept to put it back.
//! - `arranged_from`: what that is kept from, so it's kept only as it moves.
//! - `kept_places`: where a session moving onto pi's host sat, for its
//!   viewer.
//! - `tell`: whom a line Joel says from anywhere goes to, and sending it.
//! - `void`: a line said into the void, done by a program at his Return.
//! - `feedback`: what Joel says of a landing, sent where it came from.
//! - `wants`: what each session asks Joel, and his answer sent to it.
//! - `rehearsal`: the journal's words while a rehearsal's ask is weighed.
//! - `pained`: which of the daemon's lines are pains, each said so the
//!   machine's count of its own pains hears it.
//! - `inboxes`: each session's talks as the launcher shows them under
//!   its field, those still waiting in its inbox among them.
//! - `carried`: what of core's, the harness's and mycelium's merges the
//!   running system carries.
//! - `back_to_try`: which landings came back to To Try once held off it,
//!   each said once in the journal.
//! - `kept_titles`: the title of a quest kept home, read from its README
//!   here.
//! - `realm`: the realm as one making reads it, each cell judged once.
//! - `ready`: the mycelium's places, each made only while it's watched.
//! - `watching`: which of those places the watches name, as each begins.
//! - `rested`: the rest between makings of what is watched at a pace alone.
//! - `in_view`: the sessions the launcher shows, said to the node.
//! - `desk`: the cells Joel starred and was with lately, kept by address.
//! - `tally`: how many cells of a list stand each way, and how it's said.
//! - `cell_row`: a cell's row, the same in every place that shows one.
//! - `cell_spend`: what one cell spent, the watch's word or its own floor, for its page and row.
//! - `day_figures`: a cell's own, its runs and a turn, as the watch's book of today keeps them.
//! - `cell_turns`: a cell's model calls one by one, asked of the spend watch as their place shows.
//! - `started_by`: who started a cell, as the node reads it, for its page.
//! - `cells_place`: the place Cells, three groups of cells then counts.
//! - `lens`: one list of cells for a holder, twelve rows then a fold.
//! - `mycelium`: the top of Agents, eight rows, and Home's row for it.
//! - `cell_page`: one cell's page, its parts and figures, and its drawer.
//! - `cells_search`: what's typed in Cells, the cells it finds out.
//! - `asks`: the places' own asks: a star, a going to, a search.
//! - `named`: the ask whether a name is a network's, and its place.
//! - `carried_place`: the place Carried, every carry the node keeps.
//! - `starts_refused`: why Let Them Start wasn't done, in words for the foot.
//! - `traffic`: what a machine's network carries in a day, since its boot.
//! - `spend_spans`: a network's and a machine's cells' spend by hour, week, month.
//! - `spend_book`: spend-watch's books as a sum reads them, and whom they name a cell by.
//! - `typed`: whom Joel wrote to, from the harness's record of his lines.
//! - `kinds`: the kinds of record a watch may name, which the daemon is known by.
//! - `contract`: the seam with the shell, as the cases hold it.
//! - `scale`: the places held to their rows at thousands of cells.
//! - `spoken`: the launcher's words for the places below, by a thing's id.
//! - `page`: the rows a page and a list are built of, and a place's head.
//! - `survey`: the realm as those places read it, a plain view of it.
//! - `surveyed`: those places made from the realm, each by its name.
//! - `networks_place`: the place Networks, each under its shape's heading.
//! - `network_page`: one network's page, part by part.
//! - `machines_place`: the place Machines, this one first, the idle folded.
//! - `machine_page`: one machine's page, part by part.
//! - `health`: the place Health, ten checks, each by its source's judgement.
//! - `signs`: what Health reads of what other programs already judge.
//! - `spend_beat`: spend-watch's collection, shown only while its watch runs.
//! - `rent`: what the machines rented for the work cost, as spend-watch
//!   says it, read only while that is a reading of now.
//! - `heads`: cadence's two headlines, watched while Health is on screen.
//! - `open_work`: open work's count, heard as its file lands.
//! - `beside`: where the two are found, and whether each is on this machine.
//! - `causes`: why Health can't say Spec or Asked For, for its drawer.
//! - `footprint`: the place Footprint, what the whole takes of its machines.
//! - `node_cost`: what the node itself takes of each machine, in Footprint.
//! - `delivered`: what a cell's own quest delivered, and the hyphae under it, on
//!   its page.
//! - `last_spoke`: when Joel last wrote in a cell, on its drawer.
//! - `cell_ask`: a cell's ask said whole: its age, its parts, his line to it.
//! - `node`: the node followed, every kind of record Agents reads of it.
//! - `measured`: the node's machines and the agents' holds, as last told.
//! - `holds`: what the agents' slice takes of this machine, as the kernel counts it.
//! - `uses`: what each held session uses of its machine, as its node says it.
//! - `cell_uses`: what a cell uses, worded once for its page, row and drawer.
//! - `cell_traffic`: what a cell's session carried over its machine's network.
//! - `called`: what a machine is said as, the name its node says a person can say.

pub mod acts;
pub mod address;
pub mod answered;
pub mod approval;
pub mod arranged_from;
pub mod arrangement;
pub mod asker;
pub mod asks;
pub mod back_to_try;
pub mod beside;
pub mod by_page;
pub mod called;
pub mod carried;
pub mod carried_place;
pub mod carries;
pub mod causes;
pub mod cell_ask;
pub mod cell_page;
pub mod cell_row;
pub mod cell_spend;
pub mod cell_traffic;
pub mod cell_turns;
pub mod cell_uses;
pub mod cells;
pub mod cells_place;
pub mod cells_search;
pub mod clock;
pub mod closed;
pub mod closed_row;
#[cfg(test)]
pub mod contract;
pub mod day_figures;
pub mod delivered;
pub mod desk;
pub mod drawer;
pub mod feedback;
pub mod figures;
pub mod file;
pub mod floor;
pub mod footprint;
pub mod heads;
pub mod health;
pub mod holds;
pub mod in_view;
pub mod inboxes;
pub mod inputs;
pub mod joels;
pub mod kept_places;
pub mod kept_titles;
pub mod kinds;
pub mod landed;
pub mod last_spoke;
pub mod lens;
pub mod machine_page;
pub mod machine_uses;
pub mod machines_place;
pub mod makings;
pub mod measured;
pub mod mission;
pub mod mycelium;
pub mod named;
pub mod network_page;
pub mod network_repository;
pub mod networks_place;
pub mod node;
pub mod node_cost;
pub mod offers;
pub mod open_work;
pub mod own_cost;
pub mod page;
pub mod pained;
pub mod peered;
pub mod places;
pub mod portals;
pub mod posted;
pub mod read;
pub mod ready;
pub mod realm;
pub mod receipts;
pub mod recent;
pub mod rehearsal;
pub mod rent;
pub mod reopen;
pub mod rested;
pub mod returning;
pub mod ride;
pub mod row;
pub mod said;
#[cfg(test)]
mod scale;
pub mod seen;
pub mod served;
pub mod session;
pub mod shape;
pub mod shut;
pub mod signs;
pub mod sources;
pub mod spacing;
pub mod spend_beat;
pub mod spend_book;
pub mod spend_spans;
pub mod spoken;
pub mod sprout;
pub mod standing;
pub mod started_by;
pub mod starts;
pub mod starts_refused;
pub mod starts_stopped;
pub mod survey;
pub mod surveyed;
pub mod talks;
pub mod tally;
pub mod tell;
pub mod traffic;
pub mod tree;
pub mod turns;
pub mod typed;
pub mod unjoined;
pub mod unreached;
pub mod uses;
pub mod uses_far;
pub mod void;
pub mod wants;
pub mod watching;
pub mod weighed;
pub mod windows;
pub mod withdrawn;
