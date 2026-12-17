/**
 * What one reading of a reloaded host's folder mirrors can say.
 *
 * A mirror a replaced copy kept runs beside the running copy's, a
 * second clock, only until a minute after that copy last asked it:
 * then it stops itself (lib/internal/files/folder-mirror.ts), and a
 * kept one and one its session's end rested read alike. The copy asked
 * it no later than its end, which pi awaits before it builds the copy
 * that says the reload landed, so a reading a minute after that landing
 * could show no kept mirror at all. One sooner may, and how much sooner
 * it must be is not a thing a test can read from outside.
 *
 * So a second clock is a mirror kept, and a reading with none says how
 * long after the landing it was made, and where that is a minute or
 * more, that it judged nothing of mirrors. That a session's end rests
 * them at all is held without a clock by
 * tests/extensions/mesh-workflow/session-end.test.ts. reload-frees,
 * which reads a real host, runs only in test:host, so what a reading is
 * said as is held here.
 */

import { IDLE_MS } from "../../../../../lib/internal/files/folder-mirror.ts";

/** One reading of the mirror clocks a host runs, after a reload landed. */
export interface MirrorRead {
	/** How many timers call a mirror's clock. */
	readonly clocks: number;
	/** How long after the reload was seen to land the count came back. */
	readonly afterMs: number;
}

/** A reading as said: its clocks, how late it came and what that judged. */
export function mirrorReadOf(read: MirrorRead): string {
	const after = `${(read.afterMs / 1000).toFixed(1)} s after its reload landed`;
	const said = `${read.clocks} mirror clock(s) ${after}`;
	// A clock beside the running copy's is a mirror kept, however late.
	if (read.clocks > 1) return `${said}, a replaced copy's among them`;
	if (read.afterMs < IDLE_MS) return said;
	return `${said}, past the minute a kept one shows for, so of mirrors it judged nothing`;
}
