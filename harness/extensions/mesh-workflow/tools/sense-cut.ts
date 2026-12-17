/**
 * A wait for word (mesh_sense) whose node stopped answering under it.
 *
 * A node that restarts hangs up on the wait it held, and the command
 * that asked ends as where no node answers. On 16 December 2026 a wait
 * of no named time on a cloud machine ended so, told that no node
 * there kept a tray, and its cell read for itself every ten minutes
 * for a day: the wait counted five such ends over its whole life, not
 * five running, and what it said was a first read's sentence about a
 * machine with no tray at all.
 *
 * So a wait that is cut reads the tray until the node answers, a
 * minute apart, and is then asked again from what the node holds: a
 * node that began again counts from nothing, and a wait asked past its
 * old number would be answered at once with everything, or never.
 * Each restart is counted anew. What ends the trying is a count and no
 * date: sixteen reads running the node left unanswered, sixteen waits
 * running it left unanswered though it answered each read, or the
 * time the wait itself named. The session is then told once that the
 * wait is gone and how to lay it again.
 *
 * A node that keeps the tray and can't wait on it refuses a wait at
 * once beside a read that answers. A node that restarted as it was
 * asked looks the same once, so it takes two such refusals running
 * before the tray is read in the node's place.
 */

import type { Tray, TrayAnswer } from "../../../lib/mesh/sensed.ts";
import { count } from "../../../lib/ui/count.ts";

/** How long a wait leaves a node that stopped answering before it reads again. */
export const AWAY_MS = 60_000;

/** The most reads, after the first, a cut wait makes of a node that stays away. */
const READ_AGAIN_MOST = 15;

/** The most waits running a node may leave unanswered though it answers each read. */
const CUT_RUNNING_MOST = 15;

/** Under this long, a wait left unanswered was refused rather than held. */
const AT_ONCE_MS = 5_000;

/** A tray's answer that was read. */
type Read = Exclude<TrayAnswer, { readonly unanswered: string }>;

/** What a cut wait runs by: the time it has left, its pause and its stop. */
interface CutBy {
	/** The seconds left of the wait. */
	readonly left: () => number;
	readonly pause: (ms: number, signal: AbortSignal) => Promise<void>;
	readonly signal: AbortSignal;
}

/** What a cut wait came to; nothing once its signal fired. */
type AfterCut =
	| {
			/** The node answers again: wait anew from this read. */ readonly stands: Read;
	  }
	| {
			/** The node refuses to wait: read in its place from this read. */ readonly cantWait: Read;
	  }
	| { readonly gone: { readonly summary: string; readonly failed: true } };

/** What a session is told of a wait that could not be laid again. */
const gone = (why: string) => ({
	gone: {
		summary: `The wait for word of what this cell wants is gone: this machine's node stopped answering while it waited, and ${why}. This cell's senses still stand, and nothing waits on them now: lay the wait again with mesh_sense wait once mesh_sense read answers; until it does, read what they name yourself.`,
		failed: true as const,
	},
});

/**
 * One wait's reading of the times its node left it unanswered:
 * `after` reads the tray until the node answers and says how the wait
 * goes on, and `answered` is called for each wait the node answers.
 */
export function cutWaits(tray: Tray): {
	readonly answered: () => void;
	readonly after: (
		lastedMs: number,
		by: CutBy,
	) => Promise<AfterCut | undefined>;
} {
	// Waits running the node left unanswered, and whether the last was
	// refused at once beside a read that answered.
	let running = 0;
	let refused = false;
	return {
		answered: () => {
			running = 0;
			refused = false;
		},
		after: async (lastedMs, by) => {
			running += 1;
			for (let again = 0; ; again++) {
				const read = await tray.read(undefined, by.signal);
				if (by.signal.aborted) return undefined;
				if (!("unanswered" in read)) {
					const atOnce = again === 0 && lastedMs < AT_ONCE_MS;
					if (atOnce && refused) return { cantWait: read };
					refused = atOnce;
					return running > CUT_RUNNING_MOST
						? gone(
								`the node left each of the ${count(running, "wait")} asked of it since unanswered, though it answered each read`,
							)
						: { stands: read };
				}
				if (again >= READ_AGAIN_MOST) {
					return gone(
						`the node answered none of the ${count(again + 1, "read")} made of it since, a minute apart`,
					);
				}
				if (by.left() * 1000 <= AWAY_MS) {
					return gone("its time passed before the node answered again");
				}
				await by.pause(AWAY_MS, by.signal);
				if (by.signal.aborted) return undefined;
			}
		},
	};
}
