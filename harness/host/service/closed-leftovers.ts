/**
 * What a conversation kept on this machine's disk for its tools goes
 * with it when the host closes it for good: its stored tool results
 * and its page bundles (lib/core/internal/artifacts/closed.ts says
 * why the host is the one to say so, and what it costs).
 *
 * Only a close asked of the host does this, once its hold is dropped:
 * a release hands the conversation to another holder, which reads
 * both folders on, and a stop resumes it. It is two steps, and the
 * host waits on the first alone. Both folders are moved aside before
 * the close is answered, so a conversation opened again under the id
 * never has a folder removed from under it; then everything moved
 * aside is removed, awaited by nothing, and the journal says what
 * went. A removal this process's end cuts short is finished by the
 * next close, or by the next session's start.
 *
 * A conversation that ended itself inside pi is not seen here, and
 * one another hold on the machine still has is left: their folders
 * go as before, at some session's next start.
 */
import {
	type HeldRead,
	type LeftStanding,
	setAsideArtifactsOf,
	takeClosedArtifacts,
} from "../../lib/core/internal/artifacts/closed.ts";
import { RESULT_ROOT } from "../../lib/core/result/location.ts";
import { heldSessionStatus } from "../../lib/core/session/roster.ts";
import { BUNDLE_ROOT } from "../../lib/core/web/envelope/sink.ts";
import { namedConversation } from "./status.ts";

/** What the taking is done by, each given in a test. */
export interface LeftoversBy {
	/** The folders a conversation's tools keep one of its own in. */
	readonly roots?: readonly string[];
	/** Whether a hold on this machine has the conversation; every roster's reading by default. */
	readonly held?: (sessionId: string) => Promise<HeldRead>;
}

/** The two steps of a closed conversation's leftovers going. */
export interface Leftovers {
	/**
	 * Move what `sessionId`'s tools kept aside, and answer the journal's
	 * line where any of it stands all the same. Never rejects.
	 */
	setAside(sessionId: string): Promise<string | undefined>;
	/**
	 * Remove everything moved aside, this close's and what an earlier
	 * one left, and answer the journal's line of it; nothing where
	 * there was nothing. Never rejects.
	 */
	take(): Promise<string | undefined>;
}

/**
 * Take what the conversation `sessionId`, closed for good, kept for
 * its tools, saying each step's line to `say`: settles once it is
 * moved aside, and waits on no removal. Never rejects.
 */
export async function takeLeftovers(
	sessionId: string,
	say?: (line: string) => void,
	leftovers: Leftovers = closedLeftovers(),
): Promise<void> {
	const told = (line: string | undefined) => {
		try {
			if (line !== undefined) say?.(line);
		} catch {
			// A journal that takes no line: what went is gone all the same.
		}
	};
	told(await leftovers.setAside(sessionId));
	void leftovers.take().then(told);
}

/** Each folder that stands and why, as a journal's line says them. */
function standing(left: readonly LeftStanding[]): string[] {
	return left.map(({ dir, why }) => `${dir} stands, since ${why}`);
}

/** The leftovers of conversations this host closes for good. */
export function closedLeftovers(by: LeftoversBy = {}): Leftovers {
	const roots = by.roots ?? [RESULT_ROOT, BUNDLE_ROOT];
	const held = by.held ?? ((sessionId) => heldSessionStatus(sessionId));
	return {
		async setAside(sessionId) {
			try {
				const { left } = await setAsideArtifactsOf(sessionId, roots, held);
				if (left.length === 0) return undefined;
				return `${namedConversation(sessionId)}: what its tools kept wasn't all taken with its close: ${standing(left).join("; ")}`;
			} catch (error) {
				const why = error instanceof Error ? error.message : String(error);
				return `${namedConversation(sessionId)}: what its tools kept wasn't taken with its close (${why})`;
			}
		},
		async take() {
			const { took, left } = await takeClosedArtifacts(roots);
			if (took.length + left.length === 0) return undefined;
			const said = [
				...(took.length === 0
					? []
					: [
							`what closed conversations' tools kept went (${took.join(", ")})`,
						]),
				...standing(left),
			];
			return said.join("; ");
		},
	};
}
