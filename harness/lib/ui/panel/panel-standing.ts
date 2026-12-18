/**
 * The panels standing in a session, and what takes one back.
 *
 * A panel is its call's. A script in the background that asks the
 * person something holds the panel as its own, and a job stopped
 * stops its script by the call's signal (lib/core/exec/
 * call-signal.ts), which a panel never read: on 17 December a Tool
 * Gateway write's panel stood, and its row on the person's list with
 * it, for 149 seconds after its script was stopped. A guard's gate
 * follows that signal for the panels it asks (lib/guardian/
 * unanswered.ts), but a gate that shows its own panel passes no
 * guard, so the following is here, where every panel passes.
 *
 * A prompt asked for a call already stopped asks nobody. One asked
 * comes down the second its call is stopped, or ends with it still
 * standing as a script ended at its limit leaves it, answering as a
 * cancel does, and an approval stands in its session's list until it comes
 * down, so the session may take it back itself. A prompt whose asker
 * does both and says why (`PromptCloser.listed`) is left to it. A
 * call with no signal of its own has nothing to follow.
 *
 * An approval standing is also told to the call that asked, where
 * that call may move to the background (lib/core/exec/call-asks.ts),
 * so its job says what it waits on and is not taken for hung.
 */

import type { CallAsks } from "../../core/exec/call-asks.ts";
import { callAsks } from "../../core/exec/call-signal.ts";
import { callSignal, onCallEnded } from "../../core/exec/index.ts";
import { sessionSlot } from "../../core/session/index.ts";
import { OUTCOME_GLYPH } from "../outcome-glyphs.ts";
import type { PromptCloser, PromptWant } from "../types.ts";

/** An approval panel standing in a session, as its session names it. */
export interface StandingAsk {
	/** What the panel asks a yes for, which takes it back. */
	readonly title: string;
	/** The guard that asks, where one does. */
	readonly guard?: string;
	/** When it was asked, in ms: the start its row shows the person. */
	readonly since: number;
}

/** A panel standing, and what takes it down for its session. */
export interface Stood {
	readonly ask: StandingAsk;
	/** Take it back, answering whether that took it down. */
	readonly takeBack: () => boolean;
	/**
	 * The act it asks a yes for, summed as a hold sums one, where a
	 * guard asks it: the same act asked again while this stands is
	 * refused (lib/guardian/asked-already.ts).
	 */
	readonly act?: string;
	/**
	 * When its act first stood, in ms, where that was before a cut its
	 * session returned from (lib/internal/session/stood-before.ts).
	 */
	readonly first?: number;
	/** The note of the call that asked, where that call may move. */
	readonly under?: CallAsks;
}

/** The panels standing in this session, in the order they were asked. */
export function stood(): Stood[] {
	return sessionSlot<Stood[]>("pi:approval-standing", undefined, () => []);
}

/**
 * Stand `one` among `all`, its session's panels, and on the note of
 * the call that asked, where it has one. Answers what takes it off
 * both, whatever took the panel down.
 */
export function stand(all: Stood[], one: Stood): () => void {
	const told = one.under?.standing;
	all.push(one);
	told?.push(one.ask);
	return () => {
		const at = all.indexOf(one);
		if (at >= 0) all.splice(at, 1);
		const said = told?.indexOf(one.ask) ?? -1;
		if (said >= 0) told?.splice(said, 1);
	};
}

/** What a prompt's record says of each way it is taken back here. */
const VERDICT = {
	stopped: "taken back, its call stopped",
	withdrawn: "taken back by its session",
} as const;

/** The title a panel with none stands by, as its record names it. */
const UNTITLED = "A decision";

/** What of a prompt says how it stands. */
interface Asked {
	readonly title?: string;
	readonly closer?: PromptCloser;
	readonly want?: PromptWant;
}

/** A prompt standing: what closes it, and how it leaves once down. */
export interface Standing {
	/** What closes the prompt from outside, its asker's closer within it. */
	readonly closer: PromptCloser;
	/** It stands no longer, whatever took it down. */
	leave(): void;
	/** Whether the stop or the end of its call took it down. */
	stopped(): boolean;
}

/**
 * Stand the prompt `asked` describes: answers the closer to show it
 * with, which fires once the call that asked is stopped or its
 * session takes it back, or nothing where that call was stopped
 * already, and nobody is to be asked.
 */
export function standingBy(asked: Asked): Standing | undefined {
	const call = callSignal();
	if (call?.aborted) return undefined;
	const closer = asked.closer;
	if (closer?.listed)
		return { closer, leave: () => undefined, stopped: () => false };
	const taken = new AbortController();
	let cause: keyof typeof VERDICT | undefined;
	let down = false;
	const takeBack = (why: keyof typeof VERDICT): boolean => {
		if (down || cause !== undefined || closer?.signal.aborted) return false;
		cause = why;
		taken.abort();
		return true;
	};
	const callStopped = (): void => void takeBack("stopped");
	call?.addEventListener("abort", callStopped, { once: true });
	const unhearEnd = onCallEnded(callStopped);
	const under = callAsks();
	const self: Stood = {
		ask: { title: asked.title ?? UNTITLED, since: Date.now() },
		takeBack: () => takeBack("withdrawn"),
		...(under ? { under } : {}),
	};
	// A question is no approval, and is its asker's to take back. The
	// list is read here, as it is its session's: a taking back runs later.
	const unstand =
		(asked.want?.kind ?? "approval") === "approval"
			? stand(stood(), self)
			: undefined;
	return {
		closer: {
			signal: closer
				? AbortSignal.any([closer.signal, taken.signal])
				: taken.signal,
			get verdict() {
				return cause === undefined
					? (closer?.verdict ?? "")
					: `${OUTCOME_GLYPH.cancelled} ${VERDICT[cause]}`;
			},
			...(closer?.touched ? { touched: closer.touched } : {}),
			...(closer?.shown ? { shown: closer.shown } : {}),
			...(closer?.atWindow ? { atWindow: true } : {}),
			// Its asker's to say, and its own signal that it closes by.
			...(closer?.cleared ? { cleared: closer.cleared } : {}),
			...(closer?.firstSince ? { firstSince: closer.firstSince } : {}),
		},
		stopped: () => cause === "stopped",
		leave: () => {
			down = true;
			call?.removeEventListener("abort", callStopped);
			unhearEnd?.();
			unstand?.();
		},
	};
}
