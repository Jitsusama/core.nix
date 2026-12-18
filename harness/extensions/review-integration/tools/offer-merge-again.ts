/**
 * A merge its host refuses because the base moved as it merged, asked
 * again.
 *
 * Before a merge is asked of its host, the head is held to the
 * repository's gate against the base as it stands, and the base is
 * read once more after the person's say (offer-merge.ts). The host
 * still reads the base for itself as it merges, and GitHub refuses a
 * merge whose base took another commit in that moment. On 17 December
 * that no reached a session as the merge's failure, on a main that
 * took a merge about every minute, and the same merge asked again
 * unchanged, seconds later, went through.
 *
 * So the merge is asked again here, `MERGE_ASKED_AT_MOST` times in
 * all, and never blind. Before each asking after the first the head
 * is held to its gate again, as at any merge's start: a yes that
 * still stands at the host is taken, a base that has moved a path of
 * the change's has the gate read the head again, and a head that has
 * moved, or one its gate now refuses, ends the merge with that
 * refusal. So what the host is asked for is always a head whose gate
 * says yes against the base as it stands then, which is all the same
 * merge asked by hand would be. The person is not asked again: their
 * yes was to the head, which the host is held to at every asking.
 *
 * No wait is left between askings. The host's no is to a moment
 * already past, and holding the head to its gate is the time between
 * them. Only that no is asked again: any other is the host's answer
 * to what was asked, and is passed on as it came.
 */

import { baseMovedUnder } from "../../../lib/core/github-cli/index.ts";
import type { MergeOutcome } from "../../../lib/core/review/index.ts";
import type { Gate } from "../merge-gate.ts";
import { messageOf } from "./shared.ts";

/** The most times one merge is asked of its host. */
export const MERGE_ASKED_AT_MOST = 3;

/**
 * What holding a head to its repository's gate came to, where it
 * wasn't refused: the head a gate passed and the base it lands on,
 * the gate where one ran, what was said of a yes that stood, of one
 * not taken for a path weighed against the whole tree or of a base
 * that moved, or why no gate is named.
 */
export interface Held {
	readonly passed?: string;
	readonly base?: { readonly name: string; readonly at: string };
	readonly unnamed?: string;
	readonly ran?: Gate;
	readonly stood?: string;
	readonly moved?: string;
}

/** How a merge is asked of its host, and held between askings. */
interface Asking {
	/** The change, as a refusal names it. */
	readonly label: string;
	/** Ask the host for the merge. */
	readonly ask: () => Promise<MergeOutcome>;
	/** Hold the head to its gate again, as the base stands now. */
	readonly heldAgain: () => Promise<Held | { readonly refused: string }>;
}

/**
 * What the askings came to: the host's answer, how often it was
 * asked again first and what the head was last held to; a refusal of
 * the head, held again; or the host's failure to pass on, with what
 * the head was last held to.
 */
type Asked =
	| {
			readonly outcome: MergeOutcome;
			readonly held: Held;
			readonly again: number;
	  }
	| { readonly refused: string }
	| { readonly failed: unknown; readonly held: Held };

/** The base as a sentence names it, where the gate read one. */
const baseOf = (held: Held) => held.base?.name ?? "its base";

/** Whether a gate had its say on the head, by a read or a yes that stood. */
const gated = (held: Held) => held.passed !== undefined;

/** So many times, as a sentence says it. */
function times(count: number): string {
	if (count === 1) return "once";
	return count === 2 ? "twice" : `${count} times`;
}

/**
 * What a merge that went through says of the `again` askings its
 * host refused before it, or nothing where the first went through.
 */
export function askedAgainSaid(again: number, held: Held): string {
	if (again === 0) return "";
	const so = gated(held)
		? "so the head was held to its merge gate again and the merge asked again"
		: "so the merge was asked again";
	return ` Its host refused the merge ${times(again)} because ${baseOf(held)} moved as it merged, ${so}.`;
}

/** What follows the host's words once every asking is spent. */
function spent(held: Held): string {
	const each = gated(held)
		? ", the head held to its merge gate before each"
		: "";
	return `The host said so each of the ${MERGE_ASKED_AT_MOST} times the merge was asked here${each}. Not merged; merge again as it stands.`;
}

/** What a merge that isn't asked again says before why it isn't. */
function notAskedAgain(label: string, held: Held): string {
	return `The host of ${label} refused the merge because ${baseOf(held)} moved as it merged, and the merge was not asked again:`;
}

/**
 * Ask the host for a merge of a head `first` holds, and again where
 * the host says the base moved as it merged, as the file's header
 * says. Nothing is thrown: a failure of the host's is handed back for
 * its caller to say, and a head that can't be held again is refused
 * with why.
 */
export async function askedAsBaseStands(
	first: Held,
	{ label, ask, heldAgain }: Asking,
): Promise<Asked> {
	let held = first;
	for (let asked = 1; ; asked++) {
		let said: string;
		try {
			return { outcome: await ask(), held, again: asked - 1 };
		} catch (error) {
			said = messageOf(error);
			if (!baseMovedUnder(said)) return { failed: error, held };
		}
		if (asked === MERGE_ASKED_AT_MOST) {
			return { failed: new Error(`${said}\n${spent(held)}`), held };
		}
		let next: Held | { readonly refused: string };
		try {
			next = await heldAgain();
		} catch (error) {
			// A change that can't be read now is not one to ask a merge of
			// unread: the host's no stands, with what failed after it.
			next = {
				refused: `Holding the head to its merge gate again failed: ${messageOf(error).replace(/\.$/, "")}. Not merged; merge again as it stands.`,
			};
		}
		if ("refused" in next) {
			return { refused: `${notAskedAgain(label, held)}\n${next.refused}` };
		}
		held = next;
	}
}
