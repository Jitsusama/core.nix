/**
 * Whether a session is shown to be of the realm it is in, on a machine
 * a person sits at.
 *
 * Such a machine may be in two realms, and every session started with
 * no realm asked lands in the first: its environment names that realm
 * like one started there on purpose. So that a realm is listed as one
 * whose lines are carried (`settings.ts`) says nothing of whose a
 * session is, and a line typed to a session of the person's own would
 * be read by two models, kept in its hypha and carried as the first
 * realm's.
 *
 * A session is shown to be of its realm the two ways its machine's
 * node takes it as shown, before the node lets its words leave
 * (mycelium's node/document/leaves.rs, `shown_to_leave`):
 *
 * - **By its hypha:** the README of the hypha it extends names that
 *   realm as its own, on the one line of its front matter that begins
 *   so, to the letter.
 * - **By its starter:** its own presence on this machine says a
 *   starter chose its realm (`lib/mesh/presence-realm.ts`), and it
 *   extends no hypha, or one whose README can be read and says no
 *   other realm.
 *
 * Everything else is shown by neither: a session that only took the
 * realm its machine starts in, on no hypha or on one that names no
 * realm, another, or one that can't be read.
 *
 * Both are read as a line arrives: a hypha's README is rewritten as
 * its work moves, and a presence says its word from the session's
 * first publish on.
 *
 * What it can't do. Any starter's word counts here, a session's own
 * start of another among them, where the node counts only a word that
 * says the person chose: a starter hands its word on only from a
 * session whose own realm was chosen, so each is rooted in such a
 * choice, and what leaves the machine is still the node's to judge. A
 * hypha is stamped at its making with the realm of the session that
 * made it, a session that only took its realm among them, so a hypha
 * such a session made names that realm and shows every session on it.
 * A presence and a README are files the session's account can write.
 * And a line read before its session's first presence is on disk
 * reads as one whose realm nobody chose.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
	namesAnotherRealm,
	realmNamedIn,
} from "../../lib/internal/carry/above-realm.ts";
import { presenceOf } from "../../lib/mesh/presence.ts";

/** Whether a session is shown to be of its realm, and by what, or why not. */
export type Shown =
	| { readonly shown: true; readonly by: "hypha" | "starter" }
	| { readonly shown: false; readonly why: string };

/** What a session's machine holds that may show it to be of its realm. */
export interface Own {
	/** The starter's word its own presence says, where it says one. */
	readonly chosenBy?: string;
	/**
	 * The hypha it extends, where it extends one, with its README as it
	 * stands on disk, or none where that can't be read.
	 */
	readonly hypha?: { readonly readme?: string };
}

/**
 * Whether a session in the realm named `realm`, of which its machine
 * holds `own`, is shown to be of that realm: see the module comment.
 * Why not names the realm and nothing of the hypha's own words, since
 * the machine's count keeps it.
 */
export function shownOf(realm: string, own: Own): Shown {
	const { chosenBy, hypha } = own;
	const readme = hypha?.readme;
	if (readme !== undefined && realmNamedIn(readme) === realm) {
		return { shown: true, by: "hypha" };
	}
	if (chosenBy === undefined) {
		const took = `no starter chose the realm ${realm} for this session, which only took the realm its machine starts in`;
		return {
			shown: false,
			why:
				hypha === undefined
					? `${took}, and it extends no hypha that names it`
					: `${took}, and its hypha's README doesn't name it`,
		};
	}
	if (hypha === undefined) return { shown: true, by: "starter" };
	const chose = `a starter chose the realm ${realm} for this session, but its hypha's README`;
	if (readme === undefined) {
		return {
			shown: false,
			why: `${chose} can't be read to show it names no other realm`,
		};
	}
	return namesAnotherRealm(readme, realm)
		? { shown: false, why: `${chose} names another realm` }
		: { shown: true, by: "starter" };
}

/** Where a machine keeps what may show a session to be of its realm. */
export interface Kept {
	/** The folder of its sessions' presences. */
	readonly presences: string;
	/** The folder of its hyphae. */
	readonly quests: string;
}

/**
 * What this machine holds of the session `session`, on the hypha
 * `quest` where it extends one, read from `at` now. The word is its
 * own presence's alone: one its node wrote of the session on another
 * machine names that machine, and says nothing of a start here.
 */
export async function ownHere(
	session: string,
	quest: string | undefined,
	at: Kept,
): Promise<Own> {
	const presence = await presenceOf(at.presences, session);
	const chosenBy =
		presence?.machine === undefined ? presence?.realmChosenBy : undefined;
	return {
		...(chosenBy !== undefined && { chosenBy }),
		...(quest !== undefined && { hypha: readmeOf(quest, at.quests) }),
	};
}

/** The hypha `quest` under `root`, with its README where that reads. */
function readmeOf(quest: string, root: string): { readonly readme?: string } {
	try {
		return { readme: readFileSync(join(root, quest, "README.md"), "utf8") };
	} catch {
		// A README that can't be read names no realm, and shows nothing.
		return {};
	}
}
