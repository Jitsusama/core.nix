/**
 * What each unit a cell has read held, kept in its session's log so a
 * start of its pi with no wait out still knows it.
 *
 * A wait under way carries what it had read through a start
 * (sense-carried.ts). A session whose wait had just ended on word, or
 * that laid none before its pi began again, carried nothing: the
 * process that started held no reading, so the first wait laid there
 * ended on the node's telling of each sense anew, naming nothing as
 * changed, a turn for nothing at each such start (a cell holding six
 * senses, 17 December 2026, whose wait ended on word two seconds
 * before its pi began again).
 *
 * So whenever what the units held differs from what the log last
 * kept, the log keeps it ({@link STOOD_KEPT}), and each call of the
 * tool takes the newest entry up for the wants the process holds
 * nothing of. It is digests by unit and no node's own, so it reads
 * the same on the machine a carry takes the log to. A fork's log
 * holds its parent's entry, which names wants the fork never said: a
 * whole read lets go of every want the conversation doesn't hold, so
 * it costs the fork nothing.
 *
 * The keeping is bound at each use rather than once: a reload makes
 * the extension again over the same session, and what an older load
 * bound would write through a pi that is gone.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { sessionSlot } from "../../../lib/core/session/index.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import type { SenseState } from "./sense.ts";
import { type Reading, type Stood, stoodIn } from "./sense-carried.ts";

/** The custom entry that keeps what each unit a session's wants read held. */
export const STOOD_KEPT = "mesh-sense-stood";

/** The slot keeping what a session's mesh_sense holds between its calls. */
const SENSE_SLOT = "agentic-harness.mesh-workflow.sense.v1";

/** What the session `ctx` names, or the ambient one, holds of its senses. */
export function senseSlot(ctx?: Parameters<typeof sessionSlot>[1]): SenseState {
	return sessionSlot<SenseState>(SENSE_SLOT, ctx, () => ({}));
}

/**
 * What the newest {@link STOOD_KEPT} entry among `entries` says each
 * want's units held, read as distrustfully as a carried wait's; nothing
 * where the log kept none or the entry has no shape.
 */
export function stoodKeptIn(entries: readonly unknown[]): Stood | undefined {
	for (let at = entries.length - 1; at >= 0; at--) {
		const entry = entries.at(at);
		if (
			isRecord(entry) &&
			entry.type === "custom" &&
			entry.customType === STOOD_KEPT
		) {
			return isRecord(entry.data) ? stoodIn(entry.data.stood) : undefined;
		}
	}
	return undefined;
}

/** `stood` as one string, the same however its wants and units are ordered. */
function keyOf(stood: Stood): string {
	const wants = Object.entries(stood).map(
		([id, units]) => [id, Object.entries(units).sort()] as const,
	);
	return JSON.stringify(wants.sort(([a], [b]) => (a < b ? -1 : 1)));
}

/**
 * Give `reading` what `entries`, its session's log, last kept of each
 * want it holds nothing of, and have it `write` what it reads from now
 * whenever that differs from what the log holds. What the reading
 * holds of a want is the newer word and stays. With no log to read,
 * as where a carried wait is taken up before any call, the log is
 * taken to hold what the reading does: the wait brought it from there.
 */
export function takeStoodUp(
	reading: Reading,
	entries: readonly unknown[] | undefined,
	write: (stood: Stood) => void,
): void {
	const kept = entries === undefined ? undefined : stoodKeptIn(entries);
	if (kept !== undefined) reading.stood = { ...kept, ...reading.stood };
	let last = keyOf(
		entries === undefined ? (reading.stood ?? {}) : (kept ?? {}),
	);
	reading.keep = (stood) => {
		const now = keyOf(stood);
		if (now === last) return;
		write(stood);
		last = now;
	};
}

/**
 * `reading`, keeping in its session's log through `pi` what it reads
 * from now, and holding what the log `ctx` reaches kept before.
 */
export function keepStood<T extends Reading>(
	reading: T,
	pi: Pick<ExtensionAPI, "appendEntry">,
	ctx?: Pick<ExtensionContext, "sessionManager">,
): T {
	takeStoodUp(reading, ctx?.sessionManager.getBranch(), (stood) =>
		pi.appendEntry(STOOD_KEPT, { stood }),
	);
	return reading;
}
