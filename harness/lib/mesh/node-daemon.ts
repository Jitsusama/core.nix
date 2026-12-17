/**
 * One ask of a mycelium node in its daemon interface, where a client
 * says `hello` first and every answer carries the id of its ask.
 *
 * An answer here can run long, as a list of every session does, and it
 * comes a piece at a time. Each piece is searched for a line's end
 * alone and a line's pieces are joined once, so a line costs its
 * length; joined to what was held and searched whole at every piece,
 * it cost the square of it.
 */

import { connect } from "node:net";
import { isRecord } from "../internal/record.ts";
import { socketName } from "../internal/socket-name.ts";

/** The id of the hello a client opens with. */
const HELLO_ID = 1;

/** The id of the one request asked after it. */
const REQUEST_ID = 2;

/**
 * Asks the node serving `socket` one request in its daemon interface,
 * which a client opens with `hello` before any other ask, answering the
 * request's one line, or nothing when none answers within `patience`.
 */
export function askDaemon(
	socket: string | undefined,
	request: Record<string, unknown>,
	patience: number,
): Promise<string | undefined> {
	if (socket === undefined) return Promise.resolve(undefined);
	return new Promise((resolve) => {
		let settled = false;
		const asking = connect(socketName(socket));
		const settle = (answer: string | undefined) => {
			if (settled) return;
			settled = true;
			clearTimeout(waiting);
			asking.destroy();
			resolve(answer);
		};
		const waiting = setTimeout(() => settle(undefined), patience);
		asking.setEncoding("utf8");
		asking.on("connect", () =>
			asking.write(`${JSON.stringify({ id: HELLO_ID, ask: "hello" })}\n`),
		);
		asking.on(
			"data",
			wholeLines((line) => {
				if (settled) return;
				const id = answerId(line);
				if (id === HELLO_ID) {
					asking.write(`${JSON.stringify({ id: REQUEST_ID, ...request })}\n`);
				} else if (id === REQUEST_ID) {
					settle(line);
				} else {
					// A node that speaks no daemon interface answers no id.
					settle(undefined);
				}
			}),
		);
		// No node there, or one that went away: either way none answers.
		asking.on("error", () => settle(undefined));
		asking.on("close", () => settle(undefined));
	});
}

/**
 * What takes a socket's text a piece at a time and tells `heard` each
 * whole line of it, in order, keeping what follows the last line's end
 * for the piece that ends it.
 */
function wholeLines(heard: (line: string) => void): (chunk: string) => void {
	let pieces: string[] = [];
	return (chunk) => {
		let from = 0;
		for (
			let end = chunk.indexOf("\n");
			end >= 0;
			end = chunk.indexOf("\n", from)
		) {
			pieces.push(chunk.slice(from, end));
			heard(pieces.join(""));
			pieces = [];
			from = end + 1;
		}
		if (from < chunk.length) pieces.push(chunk.slice(from));
	};
}

/** The id an answer in the daemon interface carries, or nothing. */
function answerId(line: string): unknown {
	try {
		const answer: unknown = JSON.parse(line);
		return isRecord(answer) ? answer.id : undefined;
	} catch {
		// A line that is no JSON is no answer of this interface.
		return undefined;
	}
}
