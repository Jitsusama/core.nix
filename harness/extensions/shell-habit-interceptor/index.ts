/**
 * Shell Habit Interceptor Extension
 *
 * Three habits the standing rules forbid and the prompt did not stop,
 * caught as the command runs (lib/internal/shell/shell-habits.ts says how
 * often each was seen).
 *
 * A trailing `| tail -N` or `| head -N` on a build or a test run is
 * dropped without a word: pi keeps the end of what a command prints and
 * saves the rest, so the pipe only held the output back, and the
 * command's own exit status is what comes back instead of tail's.
 *
 * `sleep` sends a call that sleeps ten seconds or more to the
 * background, where it holds nothing, and says so in its result: until
 * 6 December it refused such a call, and of 546 refusals in the week
 * before, 436 came back with the sleep dropped and 71 sent to the
 * background, each a turn spent on what the guard could do itself.
 * A call under a script's can't be handed off, since it must answer
 * the script, so the script is sent to the background in its place
 * and the call runs as written: until 17 December it was refused, in
 * words that named a background a script's call hasn't got. Where
 * nothing can be handed off (in a print or JSON run, or with no job
 * host) it is refused as before, since background there would run it
 * in place and say nothing true, and the refusal says so. It is
 * mended only once every other check here has let the call through. A
 * pause that spins a core is still refused wherever it runs.
 *
 * `remote-poll` refuses a loop that waits beside a fetch or a listing
 * of a remote, in the background as in the session, naming the sense
 * that watches a pull request or a main branch's head in its place
 * (lib/internal/shell/remote-poll.ts). It redirects, so a repeat of
 * the same command goes ahead.
 *
 * `mixed-turn` refuses VM work chained after a build in one call,
 * which would hold a VM slot through the build, printing the call split
 * in two. It redirects, so a repeat of the same command goes ahead.
 *
 * `stash` lets a git stash that saves work run, and its result says
 * that no other session and no quest can see a stash, and how to bring
 * it back. It refused once and let the repeat through, like the
 * rewrite below, and is said the same way. Set to block, it refuses.
 *
 * `shell-edit` lets a redirect, `tee`, `sed -i` or `perl -i` onto a
 * file git tracks run, and its result names the files written past the
 * edit path. It refused once and let the repeat through, which held
 * work the person asked for until a second word and told the session
 * nothing the result can't. It is reported only once the sleep check
 * has let the call through, as said rather than fixed, since the guard
 * changed nothing. Set to block, it refuses every time.
 */

import { homedir } from "node:os";

import {
	type ExtensionAPI,
	isToolCallEventType,
	type ToolCallEventResult,
} from "@earendil-works/pi-coding-agent";
import { mendUnder, refusalUnder, sayUnder } from "../../lib/guardian/apply.ts";
import { declareGuards, GUARDS } from "../../lib/internal/guardian/guards.ts";
import { toldByConfig } from "../../lib/internal/priority/told-workplace.ts";
import { remotePollRefusal } from "../../lib/internal/shell/remote-poll.ts";
import {
	mixedTurnRefusal,
	STASH_SAID,
	shellEditRefusal,
	shellEditSaid,
	sleepRefusal,
	spinningPauseRefusal,
	stashRefusal,
	trackedShellEdits,
	withoutOutputCut,
} from "../../lib/internal/shell/shell-habits.ts";
import { couldHandOff } from "../../lib/jobs/hand-off.ts";
import { askMoveAbove } from "../../lib/jobs/move-above.ts";
import { stripHeredocBodies, stripShellData } from "../../lib/shell/index.ts";

/** What a call sent to the background for its sleep says in its result. */
const SENT_BACK =
	"It sleeps ten seconds or more, so it was sent to the background rather than hold the session; its result arrives as a message of its own.";

/** How a script sent to the background for a call's sleep opens its answer. */
const SLEEPS_UNDER = "A call it made sleeps ten seconds or more";

/**
 * What the guard reports of such a call. Its own result says nothing
 * of it, since the script reads that, and the script's answer does.
 */
const ABOVE_SENT_BACK =
	"It sleeps ten seconds or more under a script's call, so the script was sent to the background rather than hold the session.";

export default function shellHabitInterceptor(pi: ExtensionAPI) {
	declareGuards(
		GUARDS.stash,
		GUARDS.sleep,
		GUARDS.remotePoll,
		GUARDS.shellEdit,
		GUARDS.mixedTurn,
	);
	// The calls sent to the background for their sleep, by id.
	const sentBack = new Set<string>();
	// What a call's result is to say of what it stashed or rewrote.
	const noted = new Map<string, readonly string[]>();
	pi.on(
		"tool_call",
		async (event, ctx): Promise<ToolCallEventResult | undefined> => {
			if (!isToolCallEventType("bash", event)) return;
			const command = event.input.command;
			const stripped = stripShellData(stripHeredocBodies(command));

			const stash = stashRefusal(stripped);
			const stashed = stash
				? sayUnder(
						GUARDS.stash.name,
						{ block: true as const, reason: stash },
						"git stash",
						STASH_SAID,
						command,
					)
				: {};
			if (stashed.refusal) return stashed.refusal;
			const spinning = spinningPauseRefusal(stripped);
			if (spinning) {
				const refused = refusalUnder(
					GUARDS.sleep.name,
					{ block: true, reason: spinning },
					"A spinning pause",
					command,
				);
				if (refused) return refused;
			}
			const poll = remotePollRefusal(command);
			if (poll) {
				const refused = refusalUnder(
					GUARDS.remotePoll.name,
					{ block: true, reason: poll },
					"A loop that polls a remote",
					command,
				);
				if (refused) return refused;
			}
			// A timed run and a place's own builder are known by what this
			// machine's config tells, read for each command.
			const mixed = mixedTurnRefusal(command, await toldByConfig());
			if (mixed) {
				const refused = refusalUnder(
					GUARDS.mixedTurn.name,
					{ block: true, reason: mixed },
					"VM work chained after a build",
					command,
				);
				if (refused) return refused;
			}
			const edited = await trackedShellEdits(command, {
				cwd: ctx.cwd,
				home: homedir(),
			});
			const rewrite =
				edited.length > 0
					? sayUnder(
							GUARDS.shellEdit.name,
							{ block: true as const, reason: shellEditRefusal(edited) },
							"A shell rewrite of a tracked file",
							shellEditSaid(edited),
							command,
						)
					: {};
			if (rewrite.refusal) return rewrite.refusal;
			const handsOff = couldHandOff(event.toolCallId, ctx.mode, pi.events);
			const sleep = inBackground(event.input)
				? undefined
				: sleepRefusal(stripped, handsOff);
			if (sleep) {
				const input = event.input;
				const mended = mendUnder(
					GUARDS.sleep.name,
					{ block: true as const, reason: sleep },
					"A long sleep",
					() => {
						if (handsOff) {
							Object.assign(input, { background: true });
							return SENT_BACK;
						}
						// It answers the call it runs under, which may move instead.
						return askMoveAbove(pi.events, event.toolCallId, SLEEPS_UNDER)
							? ABOVE_SENT_BACK
							: undefined;
					},
					command,
				);
				if (mended.refusal) return mended.refusal;
				if (mended.mended === SENT_BACK) sentBack.add(event.toolCallId);
			}
			// Said last: a call a check above refused ran nothing.
			const lines = [stashed.say?.(), rewrite.say?.()].filter(
				(line) => line !== undefined,
			);
			if (lines.length > 0) noted.set(event.toolCallId, lines);

			const uncut = withoutOutputCut(command, stripped);
			if (uncut !== undefined) {
				(event.input as { command: string }).command = uncut;
			}
			return undefined;
		},
	);

	pi.on("tool_result", async (event) => {
		const said = [...(sentBack.delete(event.toolCallId) ? [SENT_BACK] : [])];
		said.push(...(noted.get(event.toolCallId) ?? []));
		noted.delete(event.toolCallId);
		if (said.length === 0) return undefined;
		return {
			content: [
				...event.content,
				...said.map((text) => ({ type: "text" as const, text })),
			],
		};
	});

	// A call another guard blocked has no tool_result, only this.
	pi.on("tool_execution_end", async (event) => {
		sentBack.delete(event.toolCallId);
		noted.delete(event.toolCallId);
	});
}

/**
 * Whether a bash call was sent to the background from the start, so a
 * sleep in it holds nothing: on 7 November, 828 of the 872 long
 * sleeps agents sent again past the guard already ran with
 * `background: true`, polling a remote run or waiting on a timer.
 */
function inBackground(input: object): boolean {
	return "background" in input && input.background === true;
}
