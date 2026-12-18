/**
 * A command that sleeps and yet holds its session where it runs, and
 * what its session is told of it as it goes to the background.
 *
 * A command read as only waiting claims no heavy work, so a carry its
 * node orders stops it or runs it again where the session lands
 * (only-waits.ts, timed-wait.ts). Any other claims, and the carry is
 * refused. On 18 December 2026 a machine was being emptied and two
 * idle sessions stayed on it for commands that did nothing but wait:
 * `python3 -c "import time,calendar; t=calendar.timegm((2026,12,18,
 * 17,0,0)); time.sleep(max(0,t-time.time())); print(...)"`, one's wake
 * at a clock time, and `while ! grep -q '^ended rc=' $o/steps.txt; do
 * sleep 30; done; ... grep -a "ready\|yes" $o/ready.log`, another's
 * wait on a run's end, unread for the backslash in its pattern.
 * Neither session was told, as it wrote its wait, that it would hold
 * it there, and each was talked off the machine by another session.
 *
 * Only the session knows what its command is for, so it is told as
 * the command starts: that this one holds it, why it is not read as a
 * wait, and the words that are. The readers stay as narrow as they
 * were: a wait read wrongly may stop a write, and one told how to say
 * itself costs a sentence.
 */

import { onlyWaits } from "./only-waits.ts";
import { isTimedWait, type ProgramText } from "./timed-wait.ts";

/** A sleep in any tongue: the shell's, or a program's own, as `time.sleep(5)`. */
const SLEEPS = /\bsleep\b/i;

/** What no wait is read past, wherever it stands (only-waits.ts). */
const UNREAD = /[\\`#]/;

/**
 * Why `command` is no wait, as far as it can be said without reading
 * it step by step: by what it holds that no wait is read past, or
 * else by what a wait's steps may run.
 */
function whyHeld(command: string): string {
	return UNREAD.test(command)
		? "it holds a backslash, a backquote or a `#`, which no wait is read past"
		: "it runs more than `sleep`, `grep`, `test`, `date`, `echo` and their like";
}

/**
 * What a session is told of `command` as it goes to the background,
 * where it sleeps and is read as no wait: that it holds the session on
 * this machine, why, and how a wait is said. Nothing for a command
 * that sleeps nowhere, which is work and knows it, and nothing for one
 * read as a wait, a program `program` says only waits here counted.
 */
export function heldSleepSaid(
	command: string,
	program?: ProgramText,
): string | undefined {
	if (!SLEEPS.test(command)) return undefined;
	if (onlyWaits(command, program) || isTimedWait(command, program)) {
		return undefined;
	}
	return [
		`While it runs, this session can't be carried to another machine at its node's order: it sleeps, yet it is not read as only waiting, since ${whyHeld(command)}.`,
		"If waiting is all it does, stop it and start it again in words that are read:",
		"`sleep SECONDS; echo WORD` for a time, which follows the session to the machine it lands on and ends when it first would have;",
		"or a loop of `grep`, `test` and `sleep` for a file, which a carry stops, saying so where the session lands.",
	].join(" ");
}
