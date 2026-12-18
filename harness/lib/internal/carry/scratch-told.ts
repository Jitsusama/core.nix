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
 * What the packing left on the machine it came from, a session that
 * carried itself was told in its own conversation before it went
 * (stays-unsaid.ts), by name alone and before anything was weighed,
 * and telling it again at every arrival would have a scratch holding
 * one hidden name steer its session each time it moved. So of that
 * it is told only where much stayed: a mebibyte or more of what it
 * needs, a folder nothing weighed, or a folder left whole for its
 * count of entries, each named with its bytes and entries, a folder
 * left whole first and then the heaviest as its done file names
 * them (scratch-goes.ts). On 18 December 2026 a session landed
 * 10 GB short of a 14 GB scratch and learnt it by listing the
 * folder. A file kept because the one here is newer isn't told: the
 * session lacks nothing where the later copy stands.
 *
 * The archive and its done file lie where a fenced command can
 * write them, and a steer is signed as the machine's. So each path
 * and why is said on one line, cut, inside quotes it can't close,
 * and the steer says the names inside them are the archive's own,
 * which nothing checked: a why of the arrival's quotes the entry it
 * stopped at. What a done file says its packing left is said as the
 * done file's word, its sums with its names, and of those it names
 * only a path of plain names under the scratch is said on, the rest
 * counted: the steer ends on a way to have one brought, which a
 * path from the root or one that climbs must not be.
 *
 * What it doesn't do: lay anything later, which only an archive
 * that wasn't there yet is, by the session's own pi
 * (scratch-late.ts), or try an archive that didn't hold up again;
 * tell a session no pi ran as it was carried what its packing left,
 * which only its arrival's record says; say whether the machine it came from still
 * stands; or remember that it told, so a whole arrival started
 * again tells again.
 */

import { FROM_MACHINE, sessionAddress } from "../../mesh/address.ts";
import { cutWhole, oneLine, plainQuotes } from "../../mesh/one-line.ts";
import { giveSteer } from "../../mesh/steer.ts";
import { count } from "../../ui/count.ts";
import { scratchSaid } from "./arrival-record.ts";
import { PI_CARRY } from "./ordered.ts";
import {
	isPastEntries,
	packedSaidIn,
	type StayedNamed,
	WHY,
} from "./scratch-goes.ts";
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
 * The fewest bytes of what a session needs that its packing left
 * for the session to be told of them where it arrives.
 */
const LEFT_TOLD_BYTES = 1024 * 1024;

/** The needed its done file names as left where the scratch was packed. */
function leftThere(laid: ScratchLaid): StayedNamed[] {
	return laid.packed?.stayed.filter((one) => one.needed) ?? [];
}

/** Whether `one` is a folder left whole for its count of entries. */
const isWhole = (one: StayedNamed) =>
	one.path.endsWith("/") && isPastEntries(one.why);

/**
 * Whether the packing left much of what the session needs on the
 * machine it came from: a folder whole, one it didn't weigh, or
 * {@link LEFT_TOLD_BYTES} in all.
 */
function leftMuch(laid: ScratchLaid): boolean {
	const { stayedNeededBytes = 0, stayedNeededUnweighed = 0 } =
		laid.packed ?? {};
	if (stayedNeededUnweighed > 0) return true;
	return stayedNeededBytes >= LEFT_TOLD_BYTES || leftThere(laid).some(isWhole);
}

/**
 * Whether the session is without something it needs of its scratch:
 * its archive wasn't laid to its end, something it lacks stayed as
 * it stood here, or its packing left much where it was packed.
 */
export function scratchLacks(laid: ScratchLaid): boolean {
	return !laid.laid || lackedHere(laid).length > 0 || leftMuch(laid);
}

/** `text` on one line, cut, inside quotes it can't close. */
function quoted(text: string): string {
	return `"${plainQuotes(cutWhole(oneLine(text), MOST_SAID))}"`;
}

/**
 * Whether `path`, as a done file names it, is of plain names under
 * the scratch: not from the root, and climbing nowhere.
 */
function isUnder(path: string): boolean {
	return path
		.replace(/\/$/, "")
		.split("/")
		.every((name) => name !== "" && name !== "." && name !== "..");
}

/**
 * `one` as it is told: its bytes and entries; a folder that says
 * none wasn't weighed, and anything else only has none said, as a
 * link does.
 */
function weightSaid(one: StayedNamed): string {
	if (one.bytes === undefined) {
		return one.path.endsWith("/") ? "not weighed" : "no bytes said";
	}
	const bytes = count(one.bytes, "byte");
	if (one.entries === undefined) return bytes;
	return `${bytes}, ${count(one.entries, "entry", "entries")}`;
}

/**
 * What a session is told of what its packing left on `from`, where
 * {@link leftMuch} says it left much, all of it as its done file's
 * word: how much it weighed, then the first it names under the
 * scratch, a folder left whole ahead of the rest, which a done file
 * from before any was weighed names by path; and a way to have one
 * brought while that machine stands.
 */
function leftSaid(laid: ScratchLaid, from: string): string[] {
	if (!leftMuch(laid)) return [];
	const {
		stayedNeededBytes = 0,
		stayedNeededUnweighed = 0,
		more,
	} = laid.packed ?? {};
	const under = leftThere(laid).filter((one) => isUnder(one.path));
	const outside = leftThere(laid).length - under.length;
	const needed = [
		...under.filter(isWhole),
		...under.filter((one) => !isWhole(one)),
	];
	const told = needed.slice(0, MOST_TOLD).map((one) => {
		const whole = isWhole(one)
			? ", a folder left whole with nothing of it brought"
			: "";
		return `${quoted(one.path)} (${weightSaid(one)})${whole}, because ${quoted(one.why)}`;
	});
	const untold = needed.length - told.length + outside;
	const inAll = [
		...(stayedNeededBytes > 0
			? [`${count(stayedNeededBytes, "byte")} weighed`]
			: []),
		...(stayedNeededUnweighed > 0
			? [`${count(stayedNeededUnweighed, "folder")} not weighed`]
			: []),
	].join(" and ");
	const sum = inAll === "" ? "" : `that is needed paths of ${inAll}, `;
	const rest = untold > 0 ? `; and ${untold} more` : "";
	const names =
		told.length === 0
			? "and it names none of them under the scratch"
			: `the heaviest${inAll === "" ? " of it" : ""}: ${told.join("; ")}${rest}`;
	return [
		`${from} still holds what this session's carry left of its hypha's scratch where it packed it.`,
		`By its done file, which nothing checked, ${sum}${names}.`,
		...(more === undefined
			? []
			: [`And ${more} more stayed there that it doesn't name, needed or not.`]),
		`Nothing brings any of it later by itself, and ${from} holds it only while that machine stands. Where the work needs one of them, have it packed as one file or copied from ${from} before that machine is emptied: say so to whoever carried this session or to the person.`,
	];
}

/**
 * How a steer names what lays `session`'s scratch once it has landed:
 * said by the one steer that awaits it.
 */
function laysLater(session: string): string {
	return `\`pi-carry lays --session ${session}\` lays`;
}

/** How a steer of a scratch that came short opens, whichever way it did. */
const OPENS = "This session's carry ";

/**
 * Whether `text` is the steer that awaits `session`'s scratch, as
 * {@link scratchLacksSaid} writes it: it opens as that steer does
 * and names the command that lays the scratch later. Its opening is
 * the harness's own words, so a name a fenced command wrote, said
 * inside another steer with its backticks kept, makes none of that
 * one (scratch-steer-back.ts).
 */
export function awaitsLaying(text: string, session: string): boolean {
	return text.startsWith(OPENS) && text.includes(laysLater(session));
}

/**
 * A scratch as an arrival's record says one was laid, with what it
 * says the packing left where it was packed, its needed counted
 * with those the laying left: a late laying writes both (`withPacked`
 * in scratch-laid.ts), and a telling made from the record says what
 * stayed on the machine left only where it reads both.
 */
export function scratchSaidWhole(scratch: unknown): ScratchLaid | undefined {
	const laid = scratchSaid(scratch);
	if (laid === undefined) return undefined;
	const said = packedSaidIn((scratch as { packed?: unknown }).packed);
	if (said === undefined) return laid;
	const { stayedNeeded, ...packed } = said;
	return { ...laid, stayedNeeded: laid.stayedNeeded + stayedNeeded, packed };
}

/**
 * What `session` is told `laid` lacks, as {@link scratchLacksSaid}
 * says it, or none where {@link scratchLacks} says it lacks nothing.
 */
export function lacksSaid(
	session: string,
	laid: ScratchLaid,
	from: string,
	record?: string,
): string[] {
	return scratchLacks(laid)
		? [scratchLacksSaid(session, laid, from, record)]
		: [];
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
 * finds what to lay by that record alone (scratch-late.ts). What
 * its packing left where it was packed follows ({@link leftSaid}),
 * and stands alone where the arrival itself left nothing out.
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
	const lays = laysLater(session);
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
	const here = [
		laid.laid
			? `${OPENS}brought its hypha's scratch to this machine but for some of it. These stay as they stand on this machine, not written over by what its carry brought, ${unchecked}: ${named}${uncounted}`
			: `${OPENS}didn't lay its hypha's scratch whole on this machine, so files it kept there may be missing. What wasn't laid, ${unchecked}: ${named}${uncounted}`,
		`${later}, and ${from} holds what wasn't laid only while that machine stands. Where one of them matters to the work, say so to whoever carried this session or to its person before that machine is stopped.`,
	];
	const parts = [
		...(!laid.laid || lacked.length > 0 ? here : []),
		...leftSaid(laid, from),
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
