/**
 * What a start that begins a session again with none owes the fence
 * its node kept for it, and says of it.
 *
 * Listing a session as begun with none frees its commands from its
 * next start (fence-begun.ts), but its node judges it by the strictest
 * fence it ever saw it in. So where the start itself starts the
 * session, which has then ended, the node is asked to lower that fence
 * first (lib/mesh/fence-lowering.ts). A no starts nothing and puts the
 * session's listings back as they were, since a none left listed would
 * lift at its next start the fence the node just refused to lower. A
 * node too old to know the ask, or none that answers, stops no start:
 * the answer says what that leaves refused.
 *
 * A session only reached, where a host or a holder still has it, is
 * started by nothing, and a node lowers no fence of a session that is
 * held: its node is asked nothing, and the answer says so.
 */

import type { Lowering } from "../../mesh/fence-lowering.ts";
import {
	type Begun,
	begunAs,
	KEPT_FOR_UNFENCED,
	sayBegun,
	unsayBegun,
} from "./fence-begun.ts";
import { listedForStage } from "./fence-stage.ts";

/** What a node asked to lower a fence said, short of a no, which starts nothing. */
export type WentOn = Exclude<Lowering, { readonly kind: "refused" }>;

/** A session taken up with none, and what its node said where asked. */
export interface TookUp {
	readonly session: string;
	readonly lowering?: WentOn;
}

/** What a session's listings say of its fence. */
export interface ListedAs {
	/** How it is listed as begun, where it is. */
	readonly begun: Begun | undefined;
	/** Whether it is listed for the fence by its id. */
	readonly staged: boolean;
}

/** What `session`'s listings say now, read before a none is listed over them. */
export function listedAs(session: string): ListedAs {
	return { begun: begunAs(session), staged: listedForStage(session) };
}

/**
 * Put `session`'s listings back as they `was`, staging it again with
 * `restage` where it was staged and is no more.
 */
export function listedAsBefore(
	session: string,
	was: ListedAs,
	restage: () => void,
): void {
	try {
		if (was.begun) sayBegun(session, was.begun);
		else unsayBegun(session);
	} catch {
		// Left listed none, as from inside a fence, which reads that folder
		// only, and where nothing was started outside one either.
	}
	if (was.staged && !listedForStage(session)) restage();
}

/** What a node goes on refusing a session it judges fenced, as it is said. */
const STAYS_REFUSED = `its commands run free, and what the node refuses a fenced session, as ${KEPT_FOR_UNFENCED}, stays refused to it`;

/**
 * A node's refusal to lower `session`'s fence, its own words first and
 * unchanged, closed where they close on no stop, then what that came to
 * here.
 */
export function loweringRefused(refusal: string, session: string): string {
	const closed = /[.!?]$/.test(refusal) ? refusal : `${refusal}.`;
	return `${closed} Nothing was started, and session ${session} is listed as it was before, so its commands run in the fence it was begun in.`;
}

/**
 * What a none's answer says after its why: for a fresh start, what
 * every none says; for a session taken up, what its node did about the
 * fence it kept, or that it was asked nothing since the session is held.
 */
export function afterNone(took: TookUp | undefined): string {
	const runs =
		"A session of it that already runs keeps its fence until it next starts, as when it parks and is woken.";
	if (took === undefined) return runs;
	const { session, lowering } = took;
	if (lowering === undefined) {
		return `${runs} Its node was asked nothing, since a host or a holder still has the session: it judges it by the fence it saw it in until the session has ended and is begun again this way.`;
	}
	switch (lowering.kind) {
		case "lowered":
			return lowering.lowered
				? `Its node lowered the fence it kept for session ${session}: ${JSON.stringify(lowering.lowered)}. Send the risk desk one finding with that object whole, by address; where its address isn't known, mesh_send to need, about the risk desk, finds it.`
				: "Its node was asked to lower the fence it kept for it, and lowered none.";
		case "unknown":
			return `This machine's node is older than the ask that lowers a fence it kept, so it goes on judging session ${session} by the fence it saw it in: ${STAYS_REFUSED}; a fresh session with none is the way to those.`;
		case "unasked":
			return `Its node wasn't asked to lower the fence it kept for it (${lowering.why}), so where it saw session ${session} fenced it judges it so still: ${STAYS_REFUSED}, until it is begun again this way once it has ended, or a fresh session with none takes its place.`;
	}
}

/** What a start's details carry of a lowering its node made. */
export function loweredDetails(
	took: TookUp | undefined,
): Record<string, unknown> {
	const lowering = took?.lowering;
	return lowering?.kind === "lowered" && lowering.lowered
		? { lowered: lowering.lowered }
		: {};
}
