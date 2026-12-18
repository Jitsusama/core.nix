/**
 * A send-back held back for a move: while a move waits for the session
 * to be free, away mode writes the run it would have sent back to work
 * into the session's log instead of starting it, so the session is free
 * at the move's next look; whichever pi opens the log next sends it on.
 *
 * Sent at once, each send-back started the next run the moment the last
 * settled, and a move looks only between runs, so a session away mode
 * kept going was never free: on 15 November a release waited out its
 * whole deadline on one (E28, tests/host/end-to-end/release-queued.test.ts).
 *
 * A start the session asked for with the reload tool is held for the
 * same way. A room's seat is started again by its node as the run that
 * asked ends, and stays where a run is under way or a job is out by
 * then, which each send-back made so: a session whose person was away
 * asked for one and it was never made (3Y8S66, counted 18 December
 * 2026). The seat says whether one waits
 * (lib/internal/reload/start-asked.ts); the pi that start makes opens
 * the log and sends the send-back on, and a start called off or
 * refused leaves the session here, which sends it on itself.
 */

import { join } from "node:path";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { isAway } from "../../lib/internal/away/state.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { startAskedWaits } from "../../lib/internal/reload/start-asked.ts";
import { readMoveNote } from "../../lib/internal/session/move.ts";
import { createPresences } from "../../lib/mesh/presence.ts";

/** The log entry a send-back held back for a move leaves. */
export const HELD_BACK_ENTRY = "away-held-back";

/**
 * How often a session that held a send-back back looks whether its move
 * was called off, as the move itself looks (mesh-workflow moving.ts),
 * or whether the start it asked for no longer waits.
 */
export const HELD_LOOK_MS = 2_000;

/** A send-back a move held back, sent on where the session opened next. */
const SENT_ON_MESSAGE = "away-sent-on";

/** What a held-back send-back keeps: the words it would have sent. */
export interface HeldBack {
	readonly text: string;
}

function isHeldBack(value: unknown): value is HeldBack {
	return isRecord(value) && typeof value.text === "string";
}

/** Whether a move waits for `session`, as its presence says. */
export function moveWaits(
	session: string,
	moving: (session: string) => unknown = (one) =>
		createPresences(join(stateDir("mesh-workflow"), "presence")).of(one)
			?.moving,
): boolean {
	return moving(session) !== undefined;
}

/**
 * Whether `session` has ended to move: its note is written, so the pi
 * that opens it next sends the held send-back on, not this one.
 */
export function movedOn(
	session: string,
	note: (session: string) => unknown = (one) => readMoveNote(one),
): boolean {
	return note(session) !== undefined;
}

/** What holding a send-back back asks of its session. */
export interface Holds {
	/** Whether a move waits for `session`. */
	moveWaits(session: string): boolean;
	/** Whether `session` has ended to move. */
	movedOn(session: string): boolean;
	/** Whether `session` is still this pi's own, its person away. */
	away(session: string): boolean;
	/** Send the run back to work with `text`, as its next turn. */
	send(text: string): void;
	/** Whether a start the session asked for waits; its seat's word by default. */
	startWaits?(): boolean;
}

/** The send-backs a session holds back, and its look at what holds them. */
export interface HeldBacks {
	/**
	 * Hold `text` back where a move waits for `session` or a start it
	 * asked for waits: whether it was held, and so is not to be sent.
	 */
	back(session: string, text: string): boolean;
	/** Stop looking, as the session shuts down. */
	stop(): void;
}

/**
 * Hold send-backs back for `pi`'s session. One held is written into
 * the log rather than started as a run, so a move finds the session
 * free and a start finds no run under way, and whichever pi opens the
 * log next sends it on ({@link sendOnHeldBack}). A move or a start
 * called off leaves the session here, which sends it on itself at its
 * next look.
 */
export function heldBacks(
	pi: Pick<ExtensionAPI, "appendEntry">,
	{ moveWaits, movedOn, away, send, startWaits = startAskedWaits }: Holds,
): HeldBacks {
	let look: ReturnType<typeof setInterval> | undefined;
	const stop = () => {
		if (look !== undefined) clearInterval(look);
		look = undefined;
	};
	return {
		back(session, text) {
			const waits = () => moveWaits(session) || startWaits();
			if (!waits()) return false;
			const held: HeldBack = { text };
			pi.appendEntry(HELD_BACK_ENTRY, held);
			stop();
			look = setInterval(() => {
				if (movedOn(session)) {
					stop();
					return;
				}
				if (waits()) return;
				stop();
				if (away(session)) send(text);
			}, HELD_LOOK_MS);
			look.unref?.();
			return true;
		},
		stop,
	};
}

function field(entry: unknown, name: string): unknown {
	return isRecord(entry) ? entry[name] : undefined;
}

/**
 * The words of a send-back held back at the end of `branch` and not yet
 * sent, or nothing: anything said in the conversation after it, a
 * message or a delivered note, means it was sent or overtaken.
 */
export function heldBackIn(branch: readonly unknown[]): string | undefined {
	for (let i = branch.length - 1; i >= 0; i--) {
		const entry = branch[i];
		const type = field(entry, "type");
		if (type === "message" || type === "custom_message") return undefined;
		if (type === "custom" && field(entry, "customType") === HELD_BACK_ENTRY) {
			const data = field(entry, "data");
			return isHeldBack(data) ? data.text : undefined;
		}
	}
	return undefined;
}

/**
 * A session opening on a log whose last word is a send-back held back
 * for a move or a start, while the person is still away: send it on now. Said as
 * a message rather than through a job, since the job host may not be
 * up yet as the session starts.
 */
export function sendOnHeldBack(pi: ExtensionAPI, ctx: ExtensionContext): void {
	if (!isAway()) return;
	let text: string | undefined;
	try {
		text = heldBackIn(ctx.sessionManager.getBranch());
	} catch {
		// No history to read: nothing was held back in it.
		return;
	}
	if (text === undefined) return;
	pi.sendMessage(
		{ customType: SENT_ON_MESSAGE, content: text, display: true },
		{ triggerTurn: true },
	);
}
