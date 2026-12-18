/**
 * A host's conversation, as the fence's census (`fence-census.ts`)
 * judges one that runs no command: by what its host's record says its
 * own tools hold it to, never by its host's environment. A host lays
 * the fence round each command of a conversation that asks it, inside
 * a process that asks none for itself, so the host's environment says
 * nothing of any one of its sessions: on 18 December the census on the
 * person's own machine counted 18 sessions unfenced with one of them
 * fenced at each command.
 *
 * The record (`lib/core/session/registry.ts`) names for each
 * conversation the loosest fence its shell and its file guard told the
 * host since it opened there, and names none until both have, so it
 * never reads tighter than the tools run. It lies in pi's state, which
 * the fence keeps read-only, so no fenced command can write itself a
 * fence there. Only the live host's own file is read. A conversation
 * whose record names a fence is claimed, as an idle pi of its own that
 * asks one is; one it says runs as it is, names no fence for, or that
 * can't be read, is unfenced, since a census that can't tell never
 * calls a session fenced.
 *
 * The stage is read the same way: by the conversation's own id and the
 * host its presence names, never by a listing the host's own
 * environment or command line names.
 */

import {
	type RecordedFence,
	recordedFence,
} from "../../core/session/registry.ts";
import type { FenceKind, Presence } from "../../mesh/presence.ts";
import { type LeftOut, leftOutUnder } from "./fence-stage.ts";

/** What a host's conversation is held to, as the census reads it. */
export interface HostedAsks {
	/** What its host's record says of its fence. */
	readonly recorded: RecordedFence;
	/**
	 * Why the stage leaves it out, or nothing where it takes it, its
	 * record names a fence, or its record can't be read, so a census of
	 * the stage judges one too many rather than one too few.
	 */
	readonly outside?: LeftOut;
}

/**
 * What the conversation `presence` names is held to, read from the
 * record its host keeps in `hosts` and the stage's folder; nothing for
 * a pi no host holds. With no `hosts` to read, no record is.
 */
export function hostedAsks(
	presence: Presence,
	place: { readonly hosts?: string; readonly stage: string },
): HostedAsks | undefined {
	const { owner } = presence;
	if (owner?.host === undefined) return undefined;
	const recorded =
		place.hosts === undefined ? "unread" : recordedFence(owner, place.hosts);
	if (recorded !== "none" && recorded !== "unsaid") return { recorded };
	// No terminal is a conversation's own, and no command line: only its
	// id and its host's key say whether the stage takes it.
	const outside = leftOutUnder(
		{ PI_SESSION_ID: presence.session },
		[],
		place.stage,
		owner.host,
		false,
	);
	return outside === undefined ? { recorded } : { recorded, outside };
}

/** How an idle conversation is judged, and why, by its host's record. */
export function idleHosted(
	claim: FenceKind,
	recorded: RecordedFence,
): {
	readonly judged: "claimed" | "unfenced";
	readonly why: string;
	readonly differs?: string;
} {
	if (recorded === "unread") {
		return {
			judged: "unfenced",
			why: `no command running, and its host's record can't be read; its presence says ${claim}`,
		};
	}
	if (recorded === "unsaid") {
		const names = "its host's record names no fence for it";
		return {
			judged: "unfenced",
			why: `no command running, and ${names}`,
			...(claim === "none"
				? {}
				: { differs: `its presence says ${claim}, ${names}` }),
		};
	}
	const differs =
		claim === recorded
			? {}
			: {
					differs: `its presence says ${claim}, its host's record says ${recorded}`,
				};
	// An idle session whose next command would run as it is counts as
	// unfenced: what copy guards against is that next command.
	return recorded === "none"
		? {
				judged: "unfenced",
				why: "its host's record says its commands run as they are",
				...differs,
			}
		: {
				judged: "claimed",
				why: `no command running; its host's record says ${recorded}`,
				...differs,
			};
}
