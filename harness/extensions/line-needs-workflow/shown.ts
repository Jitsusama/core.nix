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
 * A session is shown to be of its realm two ways, each by a
 * starter's word:
 *
 * - **By its starter:** its own presence on this machine says a
 *   starter chose its realm (`lib/mesh/presence-realm.ts`), and it
 *   extends no hypha, or one whose README can be read and says no
 *   other realm. That is the second of the two ways its machine's
 *   node takes a session as shown before it lets its words leave
 *   (mycelium's node/document/leaves.rs, `shown_to_leave`).
 * - **By its hypha:** the README of the hypha it extends names that
 *   realm as its own and says a starter chose it, each on one line
 *   of its front matter (`realm` and `realm-chosen-by`,
 *   `lib/internal/quest/fields/realm-chosen.ts`).
 *
 * A hypha whose README names the realm and no more, the node's first
 * way, shows nothing here. A hypha is stamped at its making with the
 * realm of the session that made it, one that only took the realm
 * its machine starts in among them, and every hypha open when the
 * stamp came was stamped by its folder: on a machine in two realms
 * nearly every hypha names the first, the person's own among them.
 * So the name counts only beside the word of how it came, which a
 * hypha made before that word was written doesn't say.
 *
 * Both are read as a line arrives: a presence says its word from the
 * session's first publish on, and a hypha's README is rewritten as
 * its work moves.
 *
 * What it can't do. Any starter's word counts here, a session's own
 * start of another among them, where the node counts only a word that
 * says the person chose: a starter hands its word on only from a
 * session whose own realm was chosen, so each is rooted in such a
 * choice, and what leaves the machine is still the node's to judge.
 * A line typed to a session begun in a plain terminal, on no hypha
 * or on one that doesn't say a starter chose its realm, is read by
 * no model and goes nowhere, though the work is the realm's own. A
 * presence and a README are files the session's account can write.
 * And a line read before its session's first presence is on disk
 * reads as one whose realm nobody chose.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
	namesAnotherRealm,
	realmChosenIn,
	realmNamedIn,
} from "../../lib/internal/carry/above-realm.ts";
import { chosenByHere } from "../../lib/internal/quest/fields/realm-chosen.ts";

/** Whether a session is shown to be of its realm, or why not. */
export type Shown =
	| { readonly shown: true }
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
	if (chosenBy === undefined) {
		if (hypha?.readme !== undefined && choseFor(hypha.readme, realm)) {
			return { shown: true };
		}
		const took = `no starter chose the realm ${realm} for this session, which only took the realm its machine starts in`;
		return {
			shown: false,
			why:
				hypha === undefined
					? took
					: `${took}, and its hypha's README doesn't say a starter chose that realm for it`,
		};
	}
	if (hypha === undefined) return { shown: true };
	const chose = `a starter chose the realm ${realm} for this session, but its hypha's README`;
	if (hypha.readme === undefined) {
		return {
			shown: false,
			why: `${chose} can't be read to show it names no other realm`,
		};
	}
	return namesAnotherRealm(hypha.readme, realm)
		? { shown: false, why: `${chose} names another realm` }
		: { shown: true };
}

/** Whether `readme` names `realm` as its hypha's own and says a starter chose it. */
function choseFor(readme: string, realm: string): boolean {
	return realmNamedIn(readme) === realm && realmChosenIn(readme) !== undefined;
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
	const chosenBy = await chosenByHere(at.presences, session);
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
