/**
 * A refused ordered carry, kept by the session that refused it. The
 * screen keeps nothing, so a session nobody watched couldn't tell
 * after that it was asked to go or why it stayed.
 *
 * It is kept twice. An entry in the session's log is written at once,
 * whatever the run does, and no model reads it. A note in the
 * conversation, which the model reads, is written only where the
 * session is idle: pi writes a note handed over in a run once that
 * run's turn ends and drops it where the session ends first, so a
 * note for a run that never ended would be kept nowhere, and one
 * written late could land in a conversation a carry begun since is
 * taking. A session in a run so keeps the entry alone.
 *
 * The program that empties a machine orders a session that refused
 * again each minute (modules/mycelium/empties/a-machine.sh), so the
 * same carry refused for the same why is kept again only after
 * {@link REFUSAL_KEPT_AGAIN_MS}.
 *
 * A refusal for a background command is the one a session can end
 * itself, and only it knows whether to: on 18 December 2026 an idle
 * session stayed on a machine being emptied for `python3 -c "...
 * time.sleep(...)"`, its wake at a clock time, which nothing here
 * reads as a wait, and left only when another session asked it to
 * stop the command. A note starts no turn, so an idle session read
 * its refusal when its wait ended, hours on. Such a refusal is so
 * put to the session as a turn ({@link RefusalKeeper.note}), once for
 * a job within {@link REFUSAL_KEPT_AGAIN_MS} whichever machine the
 * carries name: it says how a wait is said so a carry takes it, and
 * asks nothing where the command is work.
 */

import { automatedText } from "../../../lib/internal/automated.ts";
import { messageOf } from "../../../lib/internal/carry/message.ts";
import { carryWords } from "../../../lib/mesh/presence-carry.ts";

/** What a refused ordered carry's entry in the session's log is typed as. */
export const REFUSAL_ENTRY = "mesh-carry-refused";

/**
 * How long the same carry refused for the same why is not kept again:
 * an hour, past the thirty minutes one emptying of a machine asks for.
 */
export const REFUSAL_KEPT_AGAIN_MS = 60 * 60_000;

/** One refusal as the session's log keeps it, read by no model. */
export interface RefusalKept {
	/** The machine it would have gone to, as its order named it. */
	readonly to: string;
	/** Why it was refused, on one line, credentials out of sight. */
	readonly why: string;
	/** When it was kept, as an ISO string. */
	readonly at: string;
}

/** What keeping a refusal asks of the session. */
export interface RefusalKeeper {
	readonly idle: () => boolean;
	/** Whether a carry is taking the conversation, which keeps nothing more. */
	readonly taken: () => boolean;
	readonly kept?: ((refusal: RefusalKept) => void) | undefined;
	/** Writes words into the conversation, and starts a turn on them where `asks`. */
	readonly note?:
		| ((text: string, asks?: boolean) => void | Promise<void>)
		| undefined;
	/** Says on screen what couldn't be kept. */
	readonly say: (text: string) => void;
	readonly now: () => number;
}

/** The background job a refusal's why says holds the session, by its id. */
const HELD_BY_JOB = /\bheavy on background (j\d+)\b/;

/**
 * What a session refused for the background job `jobId` is told it
 * can do, where waiting is all the job does.
 */
function freeingSaid(jobId: string): string {
	return [
		`If ${jobId} only waits (a sleep to a time, a poll of a file), this session can free itself: stop it with the jobs tool, and start it again as \`sleep SECONDS; echo WORD\` for a time, which follows the session to the machine it lands on, or as a loop of \`grep\`, \`test\` and \`sleep\` for a file, which a carry stops, saying so where the session lands.`,
		"The carry is ordered again within minutes and goes then.",
		`If ${jobId} is work, leave it: the carry goes once it ends. Nothing else is asked, and no answer is owed.`,
	].join(" ");
}

/**
 * Keeps refusals for one session: `carry` is the carry in words, `to`
 * the machine it named. Whatever throws is said on screen and fails
 * nothing, the look at what is taking the session included.
 */
export function refusalKeeping(
	host: RefusalKeeper,
): (carry: string, to: string, why: string) => Promise<void> {
	let last:
		| { readonly carry: string; readonly why: string; readonly at: number }
		| undefined;
	// When each job was last put to the session as a turn.
	const asked = new Map<string, number>();
	return async (carry, to, raw) => {
		try {
			if (host.taken()) return;
			// As its presence says it: an error's words may hold a token.
			const why = carryWords(raw);
			const at = host.now();
			if (
				last?.carry === carry &&
				last.why === why &&
				at - last.at < REFUSAL_KEPT_AGAIN_MS
			)
				return;
			host.kept?.({ to: carryWords(to), why, at: new Date(at).toISOString() });
			last = { carry, why, at };
			if (!host.idle()) return;
			const refused = `This session refused ${carry}: ${why}. Nothing was carried; it stays here, working.`;
			const jobId = HELD_BY_JOB.exec(why)?.[1];
			const before = jobId === undefined ? undefined : asked.get(jobId);
			const asks =
				jobId !== undefined &&
				(before === undefined || at - before >= REFUSAL_KEPT_AGAIN_MS);
			if (asks) asked.set(jobId, at);
			await host.note?.(
				automatedText(
					"a carry was refused",
					jobId === undefined ? refused : `${refused} ${freeingSaid(jobId)}`,
				),
				asks,
			);
		} catch (error) {
			host.say(
				`Its refusal isn't kept in the conversation: ${messageOf(error)}`,
			);
		}
	};
}
