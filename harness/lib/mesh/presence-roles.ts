/**
 * The roles a session says in its presence: the orchestrator its quest
 * answers to, the orchestration it heads, and the person's steward
 * above it. Each is read from its quests
 * (internal/quest/fields/orchestration.ts), and the steward is kept
 * only while a live session signs with its address.
 */

import type { Orchestration } from "../internal/quest/fields/orchestration.ts";
import { heldBy, isAddress, questAddress } from "./address.ts";

/** What a peer's presence says of the orchestrations it is in. */
export interface Roles {
	/**
	 * The address of the orchestrator its quest answers to, when one is
	 * above it (see internal/quest/fields/orchestration.ts). The mesh resolves
	 * "the orchestrator" from this alone.
	 */
	readonly orchestratedBy?: string;
	/**
	 * The address of the orchestration it heads, when its quest
	 * orchestrates and it is the session playing the role: the one that
	 * signs with the quest's address, which is the one that had it first.
	 */
	readonly orchestrates?: string;
	/**
	 * The address of the person's steward above its quest, while a live
	 * session signs with it (see internal/quest/fields/orchestration.ts).
	 * Said for others to see, and trusted for one thing: a peer writes its
	 * own presence, so a send reads `person` from its own quest walk, kept
	 * only while another live presence signs with the steward's address,
	 * and only a session whose quests name no steward reads it of others,
	 * to fall to the one they name ({@link liveRoles}).
	 */
	readonly stewardedBy?: string;
}

/** The roles a presence file says, each kept only where it is an address. */
export function rolesSaid(one: Record<string, unknown>): Roles {
	const shaped = (value: unknown): value is string =>
		typeof value === "string" && isAddress(value);
	return {
		...(shaped(one.orchestratedBy)
			? { orchestratedBy: one.orchestratedBy }
			: {}),
		...(shaped(one.orchestrates) ? { orchestrates: one.orchestrates } : {}),
		...(shaped(one.stewardedBy) ? { stewardedBy: one.stewardedBy } : {}),
	};
}

/**
 * What a peer says of the orchestrations it is in: the orchestrator its
 * quest answers to, and the one it heads, which only the session signing
 * with the orchestrating quest's address does. That is the session that
 * had the quest first, since a later one leaves the address to it (see
 * address.ts), so two sessions on one orchestrating quest never both
 * play the role. And the person's steward above it, apart from both.
 */
function orchestrationRoles(
	orchestration: Orchestration,
	signature: string | undefined,
): Roles {
	const heads = orchestration.heads
		? questAddress(orchestration.heads)
		: undefined;
	return {
		...(orchestration.by
			? { orchestratedBy: questAddress(orchestration.by) }
			: {}),
		...(heads && heads === signature ? { orchestrates: heads } : {}),
		...(orchestration.steward
			? { stewardedBy: questAddress(orchestration.steward) }
			: {}),
	};
}

/** What is read of a live session: whom it signs as, and the steward it names. */
interface Signing {
	readonly session: string;
	readonly addresses: readonly string[];
	readonly stewardedBy?: string;
}

/**
 * The roles, with the steward kept only while a live session other than
 * this one signs with its address, as yieldsTo reads a signature. Read
 * from the quests alone, a steward whose window closed would keep every
 * quest below it off the person's launcher, and sends to it would reach
 * nobody; counting any session that answers to the address would keep
 * one that only ran the steward's quest earlier, which carries nothing.
 * The signature is each peer's own word, trusted here as yieldsTo trusts
 * it: a session of the person's that wrongly signs as the steward keeps
 * questions off his launcher until it stops.
 */
export function withLiveSteward(
	roles: Roles,
	live: readonly Signing[],
	session: string,
): Roles {
	const steward = roles.stewardedBy;
	if (steward === undefined) return roles;
	const there = live.some(
		(one) => one.session !== session && heldBy(one) === steward,
	);
	if (there) return roles;
	const { stewardedBy: _absent, ...rest } = roles;
	return rest;
}

/** The roles a session says, those it goes by, and a clash it takes none of. */
interface LiveRoles {
	/** What its presence says: read from its own quests alone. */
	readonly said: Roles;
	/** What it goes by: those, with the steward it fell to where it did. */
	readonly roles: Roles;
	/** The stewards live sessions name, where they name more than one. */
	readonly clash: readonly string[];
}

/**
 * The roles a session says and those it goes by, which differ only by
 * a steward it fell to.
 *
 * A session whose quests name no steward, and that is none itself,
 * falls to the one steward the live sessions other than itself name
 * as theirs, while one of them holds that address: a session heading
 * its own quest on a worker machine had no road to the person, since
 * no launcher reads what it keeps there. It is read from what every
 * presence already says, a far session's too, so no machine need say
 * anything new. Two stewards so named are a clash: it takes neither,
 * as a guess would send what needs the person to the wrong one, and
 * is handed both to say. One whose quests name a steward that is not
 * live falls to nobody, as before, and none falls before the live are
 * `counted`, when a session long ended still reads as there.
 *
 * The fall is gone by and never said: a presence that said it would
 * be read by the next session as naming that steward, and the fallen
 * would keep one another there after its last quest let it go. Each
 * name is its session's own word, trusted as a signature is: one that
 * wrongly names a live session as the steward has it told what those
 * with none above them lay for the person, until it stops or the
 * true one is named too, which is a clash. A name counts only from a
 * session other than the one that holds the address, or one presence
 * alone would draw those lines to itself, a far one's too.
 */
export function liveRoles(
	orchestration: Orchestration,
	signature: string | undefined,
	live: readonly Signing[],
	session: string,
	counted: boolean,
): LiveRoles {
	const said = withLiveSteward(
		orchestrationRoles(orchestration, signature),
		live,
		session,
	);
	const own = orchestration.steward ?? orchestration.stewards;
	if (own !== undefined || !counted) return { said, roles: said, clash: [] };
	const others = live.filter((one) => one.session !== session);
	// A session that holds the address it names has named itself: its
	// name counts for nothing, in one presence or in two.
	const holders = (address: string) =>
		others.flatMap((one) => (heldBy(one) === address ? [one.session] : []));
	const named = others.flatMap((one) => one.stewardedBy ?? []);
	const held = [...new Set(named)]
		.filter((address) => {
			const by = holders(address);
			return (
				by.length > 0 &&
				others.some(
					(one) => one.stewardedBy === address && !by.includes(one.session),
				)
			);
		})
		.sort();
	const [only, ...more] = held;
	if (only === undefined) return { said, roles: said, clash: [] };
	return more.length === 0
		? { said, roles: { ...said, stewardedBy: only }, clash: [] }
		: { said, roles: said, clash: held };
}
