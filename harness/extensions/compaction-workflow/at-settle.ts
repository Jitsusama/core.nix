/**
 * A compaction that falls due at a run's last turn, asked once the run
 * has settled.
 *
 * pi's `compact` opens by stopping the run under way, and a run whose
 * last turn is handed on at `agent_end` still counts as under way.
 * Stopped there it settles as aborted though its reply was whole, so
 * every `agent_settled` listener reads a run somebody stopped, words
 * queued at its end stay queued, and no `agent_before_settle` handler
 * runs. On 17 December a reply that ended `Needs you: nothing` took
 * no row back for 15 minutes 46 seconds that way, and on one machine 39
 * compactions in a week were asked within 50 ms of a finished reply.
 *
 * A turn handed on with `endsRun` is one after which pi asks the model
 * nothing more (lib/internal/session/turn-end.ts). Whether pi's run
 * then goes on, for words queued at its end or a handler's continue,
 * only its settle says. So such a turn with no tool result asks
 * nothing: what it found due is held until pi settles the run, and
 * asked once pi rests with no run begun since. A run that goes on
 * decides afresh at its own turns, as the run a prompt begins at the
 * settle does, so what was held is dropped for either.
 *
 * A turn with tool results is asked for on the spot, as before: its
 * run is going on, or was cut short, and is resumed as the compaction
 * lands.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";

/** What the workflow lends: how it compacts, and how it waits for rest. */
export interface SettleAsks {
	/** Compact now, resuming the run afterwards where `resume` says so. */
	readonly now: (
		ctx: ExtensionContext,
		tokens: number,
		resume: boolean,
	) => void;
	/**
	 * Call `then` once pi rests after a settle at `since` with no
	 * compaction under way and no run begun since, and never where one
	 * has.
	 */
	readonly rested: (
		ctx: ExtensionContext,
		since: number,
		then: () => void,
	) => void;
}

/**
 * Asks for the compaction a turn found due at a context of `tokens`:
 * on the spot, or once its run has settled where the turn ended it.
 */
export type AskDue = (
	ctx: ExtensionContext,
	tokens: number,
	resume: boolean,
	endsRun: boolean | undefined,
) => void;

/** Hold what a run's last turn finds due until the run has settled. */
export function askAtSettle(pi: ExtensionAPI, asks: SettleAsks): AskDue {
	// The context's size at the turn that found it due.
	let due: number | undefined;

	pi.on("agent_start", async () => {
		due = undefined;
	});

	pi.on("agent_settled", async (_event, ctx) => {
		const tokens = due;
		due = undefined;
		if (tokens === undefined) return;
		asks.rested(ctx, Date.now(), () => asks.now(ctx, tokens, false));
	});

	return (ctx, tokens, resume, endsRun) => {
		// A later turn's word replaces an earlier one's: one asked for on
		// the spot leaves nothing to ask at the settle.
		due = endsRun === true && !resume ? tokens : undefined;
		if (due === undefined) asks.now(ctx, tokens, resume);
	};
}
