/**
 * Which of the person's machines a quest's landings could be held
 * against and which they could not, and the one sentence that says
 * so wherever reach is said: a session's own reading
 * (../own-reading.ts), the missions count
 * (extensions/spend-workflow/missions.ts) and the seal's answer
 * (extensions/quest-workflow/verbs/seal-asked.ts).
 *
 * «Reached» is true only of the machines reach was read on. A machine
 * kept as not holding a landing's repository, which its host answers
 * of a commit it doesn't know, is left out of the deciding. Where a
 * landing counts by the machine furthest behind, as in a reading and
 * in the missions count, so is every machine while one of them has no
 * answer yet of a repository ({@link heldReadOn}); the seal holds each
 * machine on its own, and there only the unanswered one is. The design's
 * holder ruled on 16 December that a machine left out is named, in
 * the same words everywhere, so no reader takes «reached» as true of
 * it. The words are fixed here for that reason: a caller chooses only
 * whether the machines are named or counted.
 */

import { isMachineName } from "../../internal/machine/machine.ts";
import { count } from "../../ui/count.ts";
import type { TrunkHeld } from "./reach.ts";

/** The most machines named on either side of a reach. */
const MOST_MACHINES_NAMED = 3;

/** The most letters of a machine's name that is printed. */
const MOST_NAME_LETTERS = 32;

/** The code a machine's living sessions run that holds most of a repository's trunk. */
export interface CodeHeld {
	readonly repository: string;
	/** The commit of the harness that holds it. */
	readonly commit: string;
	/** When the first living session there loaded that commit, in milliseconds. */
	readonly loaded: number;
	/** When the point of trunk it holds was made, in milliseconds. */
	readonly made: number;
}

/**
 * What one machine holds of each ground asked of it (grounds.ts): a
 * repository's own for what its system's build holds, and the
 * harness's code in that repository for what its living sessions run
 * (machine-held.ts).
 */
export interface MachineHeld {
	readonly machine: string;
	readonly held: readonly TrunkHeld[];
	/** The grounds asked of whose host gave no answer for it. */
	readonly unanswered: readonly string[];
	/** The code behind each point it holds on a code's ground; missing where it holds none. */
	readonly running?: readonly CodeHeld[];
	/**
	 * That no living session on it says the code it runs, so nothing
	 * there can be held on a code's ground until one does.
	 */
	readonly noCodeSaid?: true;
}

/** The machines reach was read on, and those it could not be read on. */
export interface ReachRead {
	readonly read: readonly string[];
	readonly unknown: readonly string[];
}

/**
 * `machines` as reach is read where a landing counts by the machine
 * furthest behind: each with its points of trunk, less every
 * repository one of the machines has no answer of yet, which is held
 * against none of them.
 */
export function heldReadOn(machines: readonly MachineHeld[]): MachineHeld[] {
	const waiting = new Set(machines.flatMap((one) => one.unanswered));
	return machines.map((one) => ({
		...one,
		held: one.held.filter((point) => !waiting.has(point.repository)),
	}));
}

/**
 * Which of `machines` the landings in `repositories` were held
 * against, and which they could not be: a machine is read on where it
 * holds a point of one of those repositories' trunks. A landing held
 * against the harness's code names that ground in its repository's
 * place (grounds.ts). Nothing where there is no landing or no
 * machine.
 */
export function machinesReadOn(
	machines: readonly Pick<MachineHeld, "machine" | "held">[],
	repositories: ReadonlySet<string>,
): ReachRead | undefined {
	if (repositories.size === 0 || machines.length === 0) return undefined;
	const side = (wanted: boolean) =>
		machines
			.filter(
				(one) =>
					one.held.some(
						(point) =>
							repositories.has(point.repository) && Number.isFinite(point.made),
					) === wanted,
			)
			.map((one) => one.machine);
	return { read: side(true), unknown: side(false) };
}

/** One thing, one and another, or a list closed by «and». */
function together(parts: readonly string[]): string {
	if (parts.length < 2) return parts.join("");
	return `${parts.slice(0, -1).join(", ")} and ${parts.at(-1)}`;
}

/**
 * Machines as one phrase: with `named`, each once by its name, three
 * at the most, where it has a machine's shape and a name's length;
 * else, and for the rest, how many.
 */
function machinesSaid(machines: readonly string[], named: boolean): string {
	const all = [...new Set(machines)];
	const shown = named
		? all
				.filter(
					(name) => isMachineName(name) && name.length <= MOST_NAME_LETTERS,
				)
				.slice(0, MOST_MACHINES_NAMED)
		: [];
	if (shown.length === 0) return count(all.length, "machine");
	const more = all.length - shown.length;
	return together([...shown, ...(more > 0 ? [`${more} more`] : [])]);
}

/**
 * Which machines landings were held against and which they could not
 * be, as one sentence, «Reach is read on kestrel; not known on
 * tern.»: nothing where neither side names a machine.
 */
export function reachReadSaid(
	reach: ReachRead | undefined,
	named: boolean,
): string {
	const { read = [], unknown = [] } = reach ?? {};
	const sides = [
		read.length > 0 && `read on ${machinesSaid(read, named)}`,
		unknown.length > 0 && `not known on ${machinesSaid(unknown, named)}`,
	].filter((side) => side !== false);
	return sides.length === 0 ? "" : `Reach is ${sides.join("; ")}.`;
}
