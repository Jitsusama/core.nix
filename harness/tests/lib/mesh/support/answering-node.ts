/**
 * A stand-in for a node that answers each line it reads: a folder of
 * the test's own, made as each test begins, the sockets a case serves
 * in it, and their end and the folder's with the test.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach } from "vitest";
import { socketName } from "../../../../lib/internal/socket-name.ts";

/** What a test asks of its stand-in. */
export interface AnsweringNode {
	/** The test's folder, where its sockets are. */
	folder(): string;
	/**
	 * Every server the test started, each closed as the test ends: a
	 * case that serves a socket its own way adds its server here.
	 */
	readonly servers: Server[];
	/**
	 * A node at the socket in the test's folder, answering each line it
	 * reads as `answer` says, or nothing where that says none.
	 */
	serving(answer: (line: string) => string | undefined): Promise<string>;
}

/**
 * Gives each test a folder named from `prefix`, and a node to serve at
 * the socket `named` in it.
 */
export function useAnsweringNode(
	prefix: string,
	named = "work.sock",
): AnsweringNode {
	const servers: Server[] = [];
	let root = "";

	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), prefix));
	});

	afterEach(async () => {
		await Promise.all(
			servers
				.splice(0)
				.map((server) => new Promise((done) => server.close(done))),
		);
		rmSync(root, { recursive: true, force: true });
	});

	return {
		folder: () => root,
		servers,
		serving: async (answer) => {
			const socket = join(root, named);
			const server = createServer((client) => {
				client.setEncoding("utf8");
				client.on("data", (line: string) => {
					const said = answer(line.trim());
					if (said !== undefined) client.write(`${said}\n`);
				});
			});
			servers.push(server);
			await new Promise<void>((listening) =>
				server.listen(socketName(socket), listening),
			);
			return socket;
		},
	};
}
