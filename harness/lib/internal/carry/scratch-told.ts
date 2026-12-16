/**
 * The arrived session told what of its scratch its carry didn't
 * bring: the archive that wasn't laid, what stayed as it stood on
 * the machine it came to, and what its done file says the packing
 * left on the machine it came from.
 *
 * An arrival is never stopped for its scratch (arrival-lays.ts): the
 * session starts without its notes and labs, and what it lacks is
 * said on the arrival's own streams, which end with the hold that
 * ran it, and in its record. On 16 December one arrival laid its
 * archive whole and counted one needed path its packing had left
 * behind, and a rehearsal's couldn't open its archive and laid
 * nothing: neither session was told, and the second found its file
 * gone by reading for it. So the session is steered of it as the
 * arrival ends, as it is of the trees its carry left (trees-left.ts).
 *
 * The archive and the done file lie where a fenced command can write
 * them, and a steer is signed as the machine's. So each path and why
 * is said on one line, cut, inside quotes it can't close, and what
 * the done file says is said as its own words that nothing checked.
 *
 * What it doesn't do: lay anything later, or try the archive again,
 * which whoever reads the arrival's record does by arriving again;
 * name what is made again, as temporary folders and build output;
 * say whether the machine it came from still stands; or remember
 * that it told, so a whole arrival started again tells again.
 */

import { FROM_MACHINE, sessionAddress } from "../../mesh/address.ts";
import {
	cutMiddle,
	cutWhole,
	oneLine,
	plainQuotes,
} from "../../mesh/one-line.ts";
import { giveSteer } from "../../mesh/steer.ts";
import { count } from "../../ui/count.ts";
import { PI_CARRY } from "./ordered.ts";
import type { StayedNames } from "./scratch-goes.ts";
import type { ScratchLaid } from "./scratch-laid.ts";

/** How many that stayed a steer names of each kind; its record names the rest. */
const MOST_TOLD = 5;

/** The most of one path, and of its why, that a steer says. */
const PATH_SAID = 200;
const WHY_SAID = 240;

/**
 * Whether `laid` leaves the session without something it needs: its
 * archive wasn't laid to its end, or something needed stayed, here
 * or where it was packed.
 */
export function scratchLacks(laid: ScratchLaid): boolean {
	return !laid.laid || laid.stayedNeeded > 0;
}

/** `text` on one line, cut by `cut`, inside quotes it can't close. */
function quoted(text: string, cut: (text: string) => string): string {
	return `"${plainQuotes(cut(oneLine(text)))}"`;
}

/**
 * The needed of `names` as a steer says them: the first few, each
 * with why, then how many more there are, or nothing where it names
 * none that is needed.
 */
function neededSaid(names: StayedNames | undefined): string | undefined {
	const needed = (names?.stayed ?? []).filter((one) => one.needed);
	if (needed.length === 0) return undefined;
	const told = needed
		.slice(0, MOST_TOLD)
		.map(
			({ path, why }) =>
				`${quoted(path, (text) => cutMiddle(text, PATH_SAID))}, because ${quoted(why, (text) => cutWhole(text, WHY_SAID))}`,
		);
	const more = needed.length - told.length + (names?.more ?? 0);
	return `${told.join("; ")}${more > 0 ? `; and ${more} more` : ""}.`;
}

/**
 * Tells `session`, through its steer inbox under `root`, what of its
 * scratch `laid` says it lacks, where {@link scratchLacks} says it
 * lacks any: it alone knows whether it needs a file, and nothing
 * else it reads says one is missing. `from` is the machine it came
 * from, which holds what wasn't brought while it stands, and
 * `record` where the arrival's record lies, where one was written.
 * Answers the steer's file name.
 */
export function tellScratchLacks(
	root: string,
	session: string,
	laid: ScratchLaid,
	from: string,
	record?: string,
): string {
	const here = neededSaid(laid);
	const packed = neededSaid(laid.packed);
	const parts = [
		laid.laid
			? "This session's carry brought its hypha's scratch to this machine but for some of it."
			: "This session's carry didn't lay its hypha's scratch whole on this machine, so files it kept there may be missing.",
		...(here === undefined
			? []
			: [
					laid.laid
						? `These stay as they stand on this machine, not written over by what its carry brought: ${here}`
						: `What wasn't laid: ${here}`,
				]),
		...(packed === undefined
			? []
			: [
					`Its done file says these stayed on ${from}, the machine it came from, and its carry brought none of them here. In the done file's own words, which nothing here checked: ${packed}`,
				]),
		...(here === undefined && packed === undefined
			? [
					`Its arrival counts ${count(laid.stayedNeeded, "needed path")} that stayed and names none of them.`,
				]
			: []),
		`Nothing brings any of it later, and ${from} holds it only while that machine stands.`,
		...(record === undefined
			? []
			: [
					`Its arrival's record names each, ${quoted(record, (text) => text)}.`,
				]),
	];
	return giveSteer(root, sessionAddress(session), {
		text: parts.join(" "),
		from: FROM_MACHINE,
		by: PI_CARRY,
		at: new Date().toISOString(),
	});
}
