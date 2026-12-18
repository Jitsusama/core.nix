/**
 * What a session that came up long after it quit to be started again
 * is told of the time it was down.
 *
 * A session on a worker machine takes a harness laid by quitting for
 * its node to start it again, which takes seconds. On 18 December
 * 2026 one that quit so at 08:50 had no pi until 11:27. Its first
 * turn then opened on the result of the command it had been running,
 * with two cells' questions under it, as if no time had passed: no
 * line said it had been down, so it could not tell those who asked
 * why they had waited two hours and a half.
 *
 * The pi that comes up knows both times, since its mark answers the
 * entry its session wrote as it went (came-up.ts). Where they lie far
 * apart it says so, in one message the session reads ahead of what
 * reached it meanwhile. What started the pi it can't say: a harness
 * is given nothing to read of that.
 */

import type { CameUp } from "./came-up.ts";

/** The custom message a session long down is told so in. */
export const LONG_DOWN = "reload-long-down";

/**
 * What the session whose start `mark` answers is told, or nothing
 * where the mark keeps no time down, as one inside the bound keeps
 * none.
 */
export function longDownSaid(mark: CameUp): string | undefined {
	if (mark.downMs === undefined) return undefined;
	const down = lasted(mark.downMs);
	const runs = mark.runs === mark.laid ? "it" : `the harness at ${mark.runs}`;
	return [
		`This session was down ${down}.`,
		`It quit at ${mark.asked} to be started again on the harness at ${mark.laid}, and this pi came up at ${mark.at}, running ${runs}.`,
		"A start asked for comes up in seconds. What started this one, and what kept it, is not known to this pi: nothing it can read says.",
		`Whatever a peer sent meanwhile waited until now, up to ${down}. Tell each peer you answer that its message waited because this session was down, and how long.`,
	].join(" ");
}

const MS_PER_MINUTE = 60_000;
const MINUTES_PER_HOUR = 60;

/** A time down as it is said: whole minutes, in hours past the first. */
function lasted(ms: number): string {
	const minutes = Math.floor(ms / MS_PER_MINUTE);
	const hours = Math.floor(minutes / MINUTES_PER_HOUR);
	const rest = minutes % MINUTES_PER_HOUR;
	if (hours === 0) return `${rest} min`;
	return rest === 0 ? `${hours} h` : `${hours} h ${rest} min`;
}
