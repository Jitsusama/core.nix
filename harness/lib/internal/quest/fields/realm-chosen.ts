/**
 * How a hypha's realm came, kept in its README's `realm-chosen-by`
 * front matter: the word of the starter that chose the realm for the
 * session that made it, the one a presence says in `realmChosenBy`
 * (lib/mesh/presence-realm.ts), or no line at all where that session
 * only took the realm its machine starts in.
 *
 * A hypha is stamped at its making with its maker's realm, whoever
 * made it. On a machine in two realms every session started with no
 * realm asked lands in the first, a session of the person's own among
 * them, so the `realm` line alone says nothing of whose a hypha is.
 * This line says the rest, and what holds a line the person typed to
 * a session shown to be of its realm reads it
 * (extensions/line-needs-workflow/shown.ts).
 *
 * It is written once, as the hypha is made, and no verb changes it. A
 * hypha made before the line was written says none, and reads as one
 * whose realm was only taken. No node reads it: mycelium takes a
 * README's realm from the lines that begin `realm:` alone, which this
 * one doesn't. Like `realm`, it is a line in a file its session's
 * account can write, so it is no proof against a session that means
 * to lie.
 */

import { presenceOf } from "../../../mesh/presence.ts";
import { realmChosenSaid } from "../../../mesh/presence-realm.ts";

/** The front matter key a hypha's README says how its realm came under. */
export const REALM_CHOSEN_BY = "realm-chosen-by";

/** `said` as a starter's word, in a presence's own shape, or nothing. */
export function starterWord(said: unknown): string | undefined {
	return realmChosenSaid({ realmChosenBy: said }).realmChosenBy;
}

/** What the hypha above a new one says of its realm, where one is above. */
interface Above {
	readonly realm?: string;
	readonly _extra?: Readonly<Record<string, unknown>>;
}

/** The session that makes a hypha: its realm, and the word that chose it. */
export interface Maker {
	/** The realm its environment names, where it names one. */
	readonly realm?: string;
	/** The starter's word its own presence says, where it says one. */
	readonly chosenBy?: unknown;
}

/** The realm a new hypha is stamped with, and what it says of how it came. */
export interface RealmAtBirth {
	readonly realm?: string;
	/** The line to keep beside it, or nothing where the realm was taken. */
	readonly said: Readonly<Record<string, string>>;
}

/**
 * The realm of a hypha made now below `above` by `maker`, and how it
 * came. The realm is the one above's where that names one, since that
 * is where a reader looks for it, else the maker's. It came chosen
 * where the hypha above says its own did, the realm being that one's,
 * or where a starter chose that same realm for the maker; a maker
 * whose realm is another's than the one stamped chose nothing of it.
 */
export function realmAtBirth(
	above: Above | undefined,
	maker: Maker,
): RealmAtBirth {
	const realm = above?.realm ?? maker.realm;
	if (realm === undefined) return { said: {} };
	const word =
		(above?.realm === undefined
			? undefined
			: starterWord(above._extra?.[REALM_CHOSEN_BY])) ??
		(maker.realm === realm ? starterWord(maker.chosenBy) : undefined);
	return { realm, said: word === undefined ? {} : { [REALM_CHOSEN_BY]: word } };
}

/**
 * The starter's word the presence of `session` under `presences` says
 * chose its realm, read from disk now, or nothing where it says none.
 * The word is its own presence's alone: one its node wrote of the
 * session on another machine names that machine, and says nothing of
 * a start here.
 */
export async function chosenByHere(
	presences: string,
	session: string,
): Promise<string | undefined> {
	const presence = await presenceOf(presences, session);
	return presence?.machine === undefined
		? starterWord(presence?.realmChosenBy)
		: undefined;
}
