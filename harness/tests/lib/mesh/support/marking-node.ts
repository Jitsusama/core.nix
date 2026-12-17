/**
 * A stand-in for a node that keeps marks of typed lines: it serves a
 * socket, keeps what each connection asked, and answers `Typed` and
 * `WasTyped` as a node with the page's marks would, from its memory
 * alone, or as a test says.
 */

import { createServer, type Server } from "node:net";
import { socketName } from "../../../../lib/internal/socket-name.ts";

/** What a stand-in heard, and how it is ended. */
export interface MarkingNode {
	/** Each connection's requests, in the order the connections came. */
	readonly heard: unknown[][];
	close(): Promise<void>;
}

/** How a stand-in answers one request: the reply's line, or none to say nothing. */
export type MarkAnswer = (asked: Record<string, unknown>) => string | undefined;

/** Serve `path`, answering each line as `answer` says. */
export async function markingNode(
	path: string,
	answer: MarkAnswer,
): Promise<MarkingNode> {
	const heard: unknown[][] = [];
	const server: Server = createServer((socket) => {
		const said: unknown[] = [];
		heard.push(said);
		socket.setEncoding("utf8");
		socket.on("data", (chunk: string) => {
			for (const line of chunk.split("\n").filter(Boolean)) {
				const asked: Record<string, unknown> = JSON.parse(line);
				said.push(asked);
				const reply = answer(asked);
				if (reply !== undefined && socket.writable) socket.write(`${reply}\n`);
			}
		});
		// An asker hangs up once it has its line, read or not.
		socket.on("error", () => undefined);
	});
	await new Promise<void>((done) => server.listen(socketName(path), done));
	return {
		heard,
		close: () => new Promise((done) => server.close(() => done())),
	};
}

/**
 * A node that keeps marks as the page says: each `Typed` it takes is
 * kept by its session and sum, and `WasTyped` answers that session's
 * mark, as `machine`'s, or `null`.
 */
export function keepsMarks(machine: string): MarkAnswer {
	const marks = new Map<string, { at: number; session: string }>();
	const key = (said: unknown) => {
		const { session, sha } = said as { session: string; sha: string };
		return `${session} ${sha}`;
	};
	return (asked) => {
		if ("Typed" in asked) {
			const { session, at } = asked.Typed as { session: string; at: number };
			marks.set(key(asked.Typed), { at, session });
			return '{"Ok":"Typed"}';
		}
		if ("WasTyped" in asked) {
			const mark = marks.get(key(asked.WasTyped));
			return JSON.stringify({
				Ok: {
					WasTyped: mark
						? { ...mark, machine, joined: true, fenced: false }
						: null,
				},
			});
		}
		return '{"Err":"not a request: no word this stand-in knows"}';
	};
}

/** A node from before marks, as it answers either word at its own socket. */
export const fromBeforeMarks: MarkAnswer = (asked) =>
	JSON.stringify({
		Err: `not a request: unknown variant \`${Object.keys(asked)[0]}\``,
	});
