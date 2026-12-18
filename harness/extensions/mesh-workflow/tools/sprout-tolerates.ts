/**
 * mesh_sprout's `tolerates`: the keys of the taints a start's work
 * tolerates, as a call says them, and the answer to a refusal that
 * names the keys to ask again with.
 *
 * A machine declares a taint to keep work off it, as one being
 * stepped onto a new system does, and its node refuses a start that
 * names the machine in words ending `ask again with --tolerate KEY`.
 * One machine counted five such refusals in four sessions in a day.
 * The tool took no such word, so each session was
 * told of a call it could not make. A call says the keys now, each
 * goes to the node as said, and that refusal is answered with the
 * call that says them.
 *
 * The node judges a key. The tool holds no list of them and refuses
 * none by its name, only one that is not one plain word
 * (lib/mesh/sprout-tolerates.ts).
 */

import { Type } from "@sinclair/typebox";
import type { SproutAnswer } from "../../../lib/mesh/sprout.ts";
import { keysAskedFor } from "../../../lib/mesh/sprout-tolerates.ts";

/** What tolerating a taint costs, as the parameter and an answer say it. */
const COSTS =
	"A machine declares a taint to keep work off it, and work that tolerates one may be stopped or moved while its machine is stepped, so say a key only for work that can be begun again.";

/** The parameter as the tool declares it. */
export const TOLERATES = Type.Optional(
	Type.Array(Type.String(), {
		description: `Only after a start that named a machine was refused in words ending "ask again with --tolerate KEY": the keys of the taints the work tolerates, each KEY as that refusal wrote it, one plain word of letters, digits and hyphens. Each goes to the node as said, in order, and the node judges it: the tool holds no list of keys, and a key that lifts nothing is refused by the node again. ${COSTS} Left out, the work tolerates nothing; a start that names no machine goes where the node chooses and needs none. Where this machine's mycelium or its node is from before the word, nothing starts and the answer says so`,
	}),
);

/** What of a call a refusal that names keys is answered by. */
interface Asked {
	readonly tolerates?: readonly string[];
	readonly machine?: string;
}

/**
 * What is said where a start was refused in words that end on the
 * keys to ask again with: the node's own words, then the call that
 * says each key, those `asked` said already first, what tolerating
 * costs, and, where the call named a machine, the call that names
 * none. Nothing where the refusal ends any other way, or the start
 * may have begun. No name is made for it: the node refused before it
 * started anything, and the ask that works is another ask. A name
 * the call brought is said on by its caller (sprout-folder.ts).
 */
export function tolerateOwed(
	answered: Extract<SproutAnswer, { ok: false }>,
	asked: Asked,
): string | undefined {
	if (answered.mayLand) return undefined;
	const named = keysAskedFor(answered.reason);
	if (named.length === 0) return undefined;
	const keys = [...new Set([...(asked.tolerates ?? []), ...named])];
	const written = keys.map((key) => `"${key}"`).join(", ");
	const unnamed = asked.machine?.trim()
		? " Or call it with machine left out, which lets the node choose a machine that takes the work as it is; from a session on a cloud machine that call leaves folder out too, or names a repository by its host."
		: "";
	return `${answered.reason}. That is another ask, and from here it is mesh_sprout called as this call was, with tolerates: [${written}] and no name. Each key goes to the node as said, which judges it. ${COSTS}${unnamed}`;
}
