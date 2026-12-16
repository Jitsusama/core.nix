/**
 * How the worker link reads what its node says: each whole line a
 * socket's text holds, as it comes, split from worker-link.ts, which
 * holds the link.
 */

import type { Socket } from "node:net";
import type { Refused } from "./worker-link.ts";

/**
 * Calls back with each whole line a socket's text holds, as it comes.
 * A line that throws is told through `refuse`, as of the connection
 * `what` names, and the next read: a throw out of a socket's listener is
 * an uncaught exception, which ends pi. A line past `most`, its end
 * come or not, is told and held no longer, so a node gone wrong can't
 * fill pi's memory, and no tail of it is read as a line. The presence's
 * connection hangs up, since a tail there would answer the wrong request,
 * and opens again as after any drop, what went unanswered going again.
 * The watch (`skipsOverlong`) drops that one line through its end and
 * reads on: hung up, it would ask again from where it took up and hear
 * the same line, again and again, and nothing after it.
 *
 * A line comes in pieces, each searched for its end alone and all
 * joined once: joined and searched whole at every piece, a line near
 * the most would cost the square of its length (`hearAt`, node.ts).
 */
export function lines(
	socket: Socket,
	each: (line: string) => void,
	refuse: (refusal: Refused) => void,
	reads: {
		readonly what: "presence" | "watch";
		readonly most: number;
		readonly skipsOverlong?: boolean;
	},
): (chunk: string) => void {
	const { what, most } = reads;
	// The line that hasn't ended yet, as it came, and how long it is.
	let pieces: string[] = [];
	let length = 0;
	// Whether what comes until the next end of line belongs to one dropped.
	let skipping = false;
	const forget = () => {
		pieces = [];
		length = 0;
	};
	/** Tells a line past the most, answering whether the reading goes on. */
	const overlong = (): boolean => {
		forget();
		if (reads.skipsOverlong === true) {
			refuse({
				what: "unkept",
				why: `the node said it in a line over ${most} characters, which was dropped`,
			});
			return true;
		}
		refuse({ what, why: `it said a line over ${most} characters` });
		socket.destroy();
		return false;
	};
	const hear = (line: string) => {
		if (line.trim() === "") return;
		try {
			each(line);
		} catch (error) {
			refuse({ what, why: `a line it heard failed: ${String(error)}` });
		}
	};
	return (chunk) => {
		if (socket.destroyed) return;
		let from = 0;
		for (
			let end = chunk.indexOf("\n");
			end >= 0;
			end = chunk.indexOf("\n", from)
		) {
			const ended = length + end - from;
			pieces.push(chunk.slice(from, end));
			from = end + 1;
			if (skipping) {
				skipping = false;
				forget();
			} else if (ended > most) {
				if (!overlong()) return;
			} else {
				const line = pieces.join("");
				forget();
				hear(line);
			}
		}
		if (skipping || from >= chunk.length) return;
		pieces.push(chunk.slice(from));
		length += chunk.length - from;
		// Past the most with no end yet: held no longer, its tail no line.
		if (length > most) skipping = overlong();
	};
}
