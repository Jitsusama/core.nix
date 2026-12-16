/**
 * A start asked at the node's own socket may say the person is behind
 * the session that asks it, as a sprout's does, so a session started
 * by quest spawn may be let do what the person asked of its starter.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { socketName } from "../../../lib/internal/socket-name.ts";
import { startAt } from "../../../lib/mesh/node.ts";
import { SOCKET_ROOT } from "../../setup/temp-root.ts";

let root: string;
let server: Server | undefined;

beforeEach(() => {
	// Under a session's own temporary folder a socket's path runs past
	// what a socket's name may hold.
	root = mkdtempSync(
		join(process.env[SOCKET_ROOT] ?? tmpdir(), "node-start-behind-"),
	);
});

afterEach(async () => {
	await new Promise<void>((closed) =>
		server ? server.close(() => closed()) : closed(),
	);
	server = undefined;
	rmSync(root, { recursive: true, force: true });
});

/** A node that refuses each start, keeping what it was asked. */
async function refusing(asked: { Start: Record<string, unknown> }[]) {
	const socket = join(root, "work.sock");
	server = createServer((client) => {
		client.setEncoding("utf8");
		client.on("data", (line: string) => {
			asked.push(JSON.parse(line.trim()));
			client.write('{"Err":"refused"}\n');
		});
	});
	const serving = server;
	await new Promise<void>((listening) =>
		serving.listen(socketName(socket), listening),
	);
	return socket;
}

const start = { machine: "osprey", command: ["pi"] };

describe("a start asked of the node", () => {
	it("says the person is behind its asker where the asker says so", async () => {
		const asked: { Start: Record<string, unknown> }[] = [];
		const socket = await refusing(asked);
		const saying = { ...start, behind: true as const };

		await startAt(socket, saying);

		expect(asked).toMatchObject([{ Start: { behind: true } }]);
	});

	it("says nothing of who is behind its asker where the asker says nothing", async () => {
		const asked: { Start: Record<string, unknown> }[] = [];
		const socket = await refusing(asked);

		await startAt(socket, start);

		expect(asked.map((ask) => "behind" in ask.Start)).toEqual([false]);
	});
});
