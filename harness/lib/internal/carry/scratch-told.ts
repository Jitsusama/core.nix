/**
 * The arrived session told what of its scratch the arrival didn't
 * lay: the archive that wasn't read to its end, and what stayed as
 * it stood on the machine it came to.
 *
 * An arrival is never stopped for its scratch (arrival-lays.ts): the
 * session starts without its notes and labs, and what it lacks is
 * said on the arrival's own streams, which end with the hold that
 * ran it, and in its record. On 16 December a rehearsal's arrival
 * couldn't open its archive and laid nothing; the session wasn't
 * told, and found its file gone by reading for it. So the session
 * is steered of it as the arrival ends, as it is of the trees its
 * carry left (trees-left.ts).
 *
 * Only what the arrival alone knows is told. What the packing left
 * on the machine it came from, a session that carried itself was
 * told in its own conversation before it went (stays-unsaid.ts), and
 * telling it again at every arrival would have a scratch holding one
 * hidden name steer its session each time it moved. A file kept
 * because the one here is newer isn't told either: the session lacks
 * nothing where the later copy stands.
 *
 * The archive lies where a fenced command can write it, and a steer
 * is signed as the machine's. So each path and why is said on one
 * line, cut, inside quotes it can't close, and the steer says the
 * names inside them are the archive's own, which nothing checked:
 * a why of the arrival's quotes the entry it stopped at.
 *
 * What it doesn't do: lay anything later, which only an archive
 * that wasn't there yet is, by the session's own pi
 * (scratch-late.ts), or try an archive that didn't hold up again;
 * tell a session no pi ran as it was carried what its packing left,
 * which only its arrival's record says; say whether the machine it
 * came from still stands; or remember that it told, so a whole
 * arrival started again tells again.
 */

import { FROM_MACHINE, sessionAddress } from "../../mesh/address.ts";
import { cutWhole, oneLine, plainQuotes } from "../../mesh/one-line.ts";
import { giveSteer } from "../../mesh/steer.ts";
import { PI_CARRY } from "./ordered.ts";
import { type StayedNamed, WHY } from "./scratch-goes.ts";
import { ARCHIVE_ABSENT, type ScratchLaid } from "./scratch-laid.ts";
import { PARTS_AWAITED } from "./scratch-late-parts.ts";
import { scratchArchiveOf } from "./scratch-packed.ts";

/** How many that stayed a steer names; its record names the rest. */
const MOST_TOLD = 5;

/**
 * The most of one path, and of its why, that a steer says. A record
 * cut each already (scratch-goes.ts); this holds whatever comes.
 */
const MOST_SAID = 260;

/**
 * Those the laying left that the session lacks: the needed, but for
 * a file kept because the one here is newer.
 */
function lackedHere(laid: ScratchLaid): StayedNamed[] {
	return laid.stayed.filter((one) => one.needed && one.why !== WHY.newer);
}

/**
 * Whether the arrival left the session without something it needs
 * of its scratch: its archive wasn't laid to its end, or something
 * it lacks stayed as it stood here.
 */
export function scratchLacks(laid: ScratchLaid): boolean {
	return !laid.laid || lackedHere(laid).length > 0;
}

/** `text` on one line, cut, inside quotes it can't close. */
function quoted(text: string): string {
	return `"${plainQuotes(cutWhole(oneLine(text), MOST_SAID))}"`;
}

/**
 * What `session` is told of what `laid` says it was left without of
 * its scratch, where {@link scratchLacks} says it was: it alone
 * knows whether it needs a file, and nothing else it reads says one
 * is missing. The archive is named first, where it wasn't laid, so
 * its why is never among those only counted. `from` is the machine
 * it came from, which holds what wasn't laid while it stands, and
 * `record` where the arrival's record lies, where one was written.
 * An archive that wasn't there yet is said to be laid once it lands,
 * as parts still on their way are once all have, and by what, only
 * where a `record` was written: the session's pi
 * finds what to lay by that record alone (scratch-late.ts).
 */
export function scratchLacksSaid(
	session: string,
	laid: ScratchLaid,
	from: string,
	record?: string,
): string {
	const archive = scratchArchiveOf(session);
	const lacked = lackedHere(laid);
	const inOrder = [
		...lacked.filter(({ path }) => path === archive),
		...lacked.filter(({ path }) => path !== archive),
	];
	const told = inOrder
		.slice(0, MOST_TOLD)
		.map(({ path, why }) => `${quoted(path)}, because ${quoted(why)}`);
	const untold = inOrder.length - told.length;
	const named = `${told.join("; ")}${untold > 0 ? `; and ${untold} more` : ""}.`;
	const uncounted =
		laid.more === undefined
			? ""
			: ` And ${laid.more} more stayed that it doesn't name, needed or not.`;
	const awaited = lacked.some(
		({ path, why }) => path === archive && why.startsWith(ARCHIVE_ABSENT),
	);
	const follow = lacked.some(({ why }) => why.startsWith(PARTS_AWAITED));
	const lays = `\`pi-carry lays --session ${session}\` lays`;
	const asked = `which a pi of this harness asks as a turn of this session next begins on this machine, while this arrival's record still names`;
	const after =
		"and the session is told then; nothing else of it is laid later by itself";
	const later =
		record === undefined || !(awaited || follow)
			? "Nothing lays any of it later by itself"
			: awaited
				? `Where the archive lands later, ${lays} it, ${asked} it, ${after}`
				: `Once every part has landed, ${lays} them, ${asked} them, ${after}`;
	const unchecked =
		"in the arrival's words, where a name is the archive's own and nothing checked it";
	const parts = [
		laid.laid
			? `This session's carry brought its hypha's scratch to this machine but for some of it. These stay as they stand on this machine, not written over by what its carry brought, ${unchecked}: ${named}${uncounted}`
			: `This session's carry didn't lay its hypha's scratch whole on this machine, so files it kept there may be missing. What wasn't laid, ${unchecked}: ${named}${uncounted}`,
		`${later}, and ${from} holds what wasn't laid only while that machine stands. Where one of them matters to the work, say so to whoever carried this session or to its person before that machine is stopped.`,
		...(record === undefined
			? []
			: [`Its arrival's record says the same, ${quoted(record)}.`]),
	];
	return parts.join(" ");
}

/**
 * Tells `session`, through its steer inbox under `root`, what
 * {@link scratchLacksSaid} says of `laid`. Answers the steer's file
 * name.
 */
export function tellScratchLacks(
	root: string,
	session: string,
	laid: ScratchLaid,
	from: string,
	record?: string,
): string {
	return giveSteer(root, sessionAddress(session), {
		text: scratchLacksSaid(session, laid, from, record),
		from: FROM_MACHINE,
		by: PI_CARRY,
		at: new Date().toISOString(),
	});
}
