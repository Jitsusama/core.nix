/**
 * What the tests of a conclude that asks where a merged change has
 * reached run in: a fresh quests root and a folder of sockets around
 * each test, with no node of the machine's own to ask, and a node a
 * case starts that says the machine kestrel is built from one commit.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, vi } from "vitest";
import {
	keepOfCommit,
	trunkHeldDir,
} from "../../../../lib/mesh/looks/trunk-held.ts";
import { SOCKET_ROOT } from "../../../setup/temp-root.ts";

/** The commit the machine kestrel is built from. */
const COMMIT = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";

/**
 * Set a quests root named from `quests` and a folder of sockets named
 * from `short` around every test of the file, `short` kept brief since
 * a socket's path is held to a hundred bytes or so. Gives the root of
 * the test running, and a way to start its node.
 */
export function aRootAndNodeEachCase(quests: string, short: string) {
	let root = "";
	let sockets = "";
	let node: Server | undefined;

	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), quests));
		sockets = mkdtempSync(join(process.env[SOCKET_ROOT] ?? tmpdir(), short));
		vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
		// No node of the machine's own is asked: a case names the one it has.
		vi.stubEnv("XDG_RUNTIME_DIR", join(sockets, "none"));
	});

	afterEach(async () => {
		await new Promise<void>((closed) =>
			node ? node.close(() => closed()) : closed(),
		);
		node = undefined;
		rmSync(root, { recursive: true, force: true });
		rmSync(sockets, { recursive: true, force: true });
		vi.restoreAllMocks();
	});

	return {
		/** The quests root of the test running. */
		root: () => root,
		/**
		 * Start a node that says kestrel is built from a commit whose
		 * build holds the widgets' trunk as of `made`, a fact kept at
		 * `at`, reached as a worker machine reaches its node.
		 */
		kestrelHolds: async (made: number, at: number): Promise<void> => {
			const answer = JSON.stringify({
				Ok: {
					Machines: [
						{ name: "kestrel", built_from: { commit: COMMIT, since: 1 } },
					],
				},
			});
			const server = createServer((client) => {
				client.on("error", () => client.destroy());
				client.on("data", () => client.end(`${answer}\n`));
			});
			node = server;
			const path = join(sockets, "node.sock");
			await new Promise<void>((listening) => server.listen(path, listening));
			vi.stubEnv("MYCELIUM_WORKER_SOCKET", path);
			keepOfCommit(trunkHeldDir(), COMMIT, "github.com/acme/widgets", made, at);
		},
	};
}
