/**
 * A peer saying its own stuck word: what its session's runs, its
 * guards, its questions, its jobs and its person's absence tell the
 * watch (lib/mesh/own-stuck.ts), weighed as a run starts and settles,
 * as refused calls end and on a clock of its own, since a question
 * out, a job past its limit and a silent step are told by time alone.
 */

import type {
	ExtensionAPI,
	MessageEndEvent,
} from "@earendil-works/pi-coding-agent";
import type { SessionRef } from "../../../lib/core/session/index.ts";
import { onGuardReport } from "../../../lib/guardian/report.ts";
import { heldCalls } from "../../../lib/internal/away/state.ts";
import { shortId } from "../../../lib/mesh/message.ts";
import type { Awaiting } from "../../../lib/mesh/owed.ts";
import { createStuckWatch } from "../../../lib/mesh/own-stuck.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import type { Presences } from "../../../lib/mesh/presence.ts";

/** What of a peer's state its stuck word is weighed from. */
interface StuckOn {
	readonly peer: Pick<Peer, "session" | "setStuck"> | undefined;
	/** The session's context, which names its conversation on a clock. */
	readonly ctx: SessionRef | undefined;
	readonly presences: Pick<Presences, "of">;
	readonly awaiting: Pick<Awaiting, "silent">;
	/** Prompts open for the person. */
	readonly prompts: number;
	/** How often the session looks again, which this weighs at. */
	readonly lookAgainMs: number;
}

/**
 * What follows this peer's session for what holds it, told of each
 * event by the handler that hears it (runs.ts, heavy.ts,
 * start-hearing.ts), and says so in its presence. `state` gives the peer's state, which is made after
 * this is.
 */
export function createStuckSaying(
	pi: Pick<ExtensionAPI, "events">,
	state: () => StuckOn,
) {
	let watch = createStuckWatch(Date.now());
	let clock: ReturnType<typeof setInterval> | undefined;
	const weigh = () => {
		const m = state();
		const peer = m.peer;
		if (!peer) return;
		const now = Date.now();
		try {
			peer.setStuck(
				watch.word(
					{
						held: heldCalls(m.ctx),
						silent: m.awaiting
							.silent(now)
							.map(({ message, waitingOn, sent }) => ({
								id: shortId(message),
								sent,
								waitingOn,
							})),
						// As its presence says them, which is what a reader sets
						// the word beside.
						waits: m.presences.of(peer.session)?.waits ?? [],
						panelOpen: m.prompts > 0,
					},
					now,
				),
			);
		} catch {
			// A context gone stale as its session was switched out: the
			// session that took its place weighs its own.
		}
	};
	if (pi.events) {
		onGuardReport(pi.events, (report) => {
			if (report.kind === "refused") {
				watch.refused(Date.now(), report.guard, report.title);
			}
		});
	}
	return {
		/**
		 * The session started: what an earlier one knew is none of its,
		 * and it is weighed at the pace the session looks again.
		 */
		started() {
			watch = createStuckWatch(Date.now());
			clearInterval(clock);
			clock = setInterval(weigh, state().lookAgainMs);
			clock.unref?.();
		},
		/** The session is shutting down: nothing weighs it more. */
		stopped() {
			clearInterval(clock);
			clock = undefined;
		},
		runBegan() {
			watch.runBegan(Date.now());
			weigh();
		},
		thinking: () => watch.thinking(Date.now()),
		stepped: (tool: string, detail?: string) =>
			watch.stepped(Date.now(), tool, detail),
		sign: () => watch.sign(Date.now()),
		callEnded() {
			if (watch.callEnded(Date.now())) weigh();
		},
		/**
		 * A message ended: the model's answer says whether its call
		 * failed, and the run's last answer is how the run ended.
		 */
		answered(message: MessageEndEvent["message"]) {
			if (message.role !== "assistant") return;
			watch.answered(
				Date.now(),
				message.stopReason === "error"
					? { error: message.errorMessage ?? "" }
					: undefined,
			);
		},
		runEnded: () => watch.runEnded(Date.now()),
		/** pi settled, with no try of its own left: the session rests. */
		settled(stopped: boolean) {
			watch.settled(stopped);
			weigh();
		},
	};
}
