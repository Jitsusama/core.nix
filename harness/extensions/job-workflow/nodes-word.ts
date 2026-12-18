/**
 * A cut-off notice held for its node's word.
 *
 * A session its machine's node regrew comes back to two words: this
 * extension's, that it was cut off and should carry on and rerun what
 * still matters (cut-off.ts), and its node's, that it stands in a new
 * hold and what ran in the old one went with it. The notice was said
 * as the session started and the node's word seconds later, where the
 * inboxes are first taken: on 16 December 2026 a regrown session acted
 * on «rerun» eleven seconds after its regrow and read only then that
 * its commands and senses were gone.
 *
 * So on a machine whose node can regrow a session, a worker machine,
 * the notice waits for the first read of the session's inboxes
 * (lib/mesh/regrown-word.ts). Where that read holds the node's word,
 * the word is taken from the steerer and said first in the one
 * notice; where it holds none, the notice is said alone, as before.
 * Nothing said of the read within `NODES_WORD_WAIT_MS`, as where the
 * mesh never started, it is said alone then: a session is never left
 * untold of what was cut off.
 *
 * Elsewhere no node regrows a session, and the notice is said at once.
 */

import {
	onSteersFirstRead,
	takeRegrownWord,
} from "../../lib/mesh/regrown-word.ts";
import { workerSocket } from "../../lib/mesh/worker-socket.ts";

/**
 * How long a notice waits to hear that the session's inboxes were
 * first read. The steerer takes them once every extension has
 * started, or behind pi's first prompt where one is on its way, and
 * reads each off the thread; this allows for a loaded machine's
 * start and disk, and past it the mesh is taken not to have started.
 */
export const NODES_WORD_WAIT_MS = 15_000;

/** What pi's bus is to this file: somewhere to hear. */
interface Bus {
	on(channel: string, handler: (data: unknown) => void): () => void;
}

/** A notice held, until it is said or let go. */
export interface HeldNotice {
	/**
	 * Says it now, alone, if it is still unsaid: for a runtime that is
	 * being replaced, whose outbox hands on what it holds.
	 */
	sayNow(): void;
	/** Lets it go unsaid: the session's log still says it was cut off. */
	stop(): void;
}

/**
 * Says a notice through `say`, with its node's word where the first
 * read of `session`'s inboxes holds one, and with none otherwise. `say`
 * is called once at most, and at once where `env` names no worker
 * socket or the session can't be named.
 */
export function sayWithNodesWord(
	bus: Bus,
	session: string | undefined,
	say: (nodesWord: string | undefined) => void,
	env: NodeJS.ProcessEnv = process.env,
): HeldNotice {
	let done = false;
	let later: ReturnType<typeof setImmediate> | undefined;
	let timer: ReturnType<typeof setTimeout> | undefined;
	let offWord: (() => void) | undefined;
	let offRead: (() => void) | undefined;
	const letGo = (): boolean => {
		if (done) return false;
		done = true;
		clearTimeout(timer);
		clearImmediate(later);
		offWord?.();
		offRead?.();
		return true;
	};
	const held: HeldNotice = {
		sayNow: () => {
			if (letGo()) say(undefined);
		},
		stop: () => {
			letGo();
		},
	};
	if (session === undefined || workerSocket(env) === undefined) {
		held.sayNow();
		return held;
	}
	offWord = takeRegrownWord(bus, session, (word) => {
		if (!letGo()) return false;
		say(word);
		return true;
	});
	offRead = onSteersFirstRead(bus, session, () => {
		// A tick on: the look that just ended may have handed the session
		// other words as a prompt, and pi refuses a second beside one it
		// has not yet begun, so the outbox must see that one under way.
		later ??= setImmediate(held.sayNow);
	});
	timer = setTimeout(held.sayNow, NODES_WORD_WAIT_MS);
	// The wait never holds up a pi that is otherwise ready to end.
	timer.unref();
	return held;
}
