/**
 * Asking a node's own socket whether it laid a steer: what is sent,
 * and what a node there, none there and no socket at all read as.
 */
import { mkdtempSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { wasSteeredAt } from "../../../lib/mesh/node-steered.ts";
import { SOCKET_ROOT } from "../../setup/temp-root.ts";

const ASKED = { address: "AB12CD", name: "1-a.json", sha: "0f" };

let server: Server | undefined;
afterEach(() => {
	server?.close();
	server = undefined;
});

/**
 * A folder for a socket: the run's short one where it names one, since
 * a socket's path past 108 bytes can't be listened on.
 */
function socketDir(): string {
	return mkdtempSync(join(process.env[SOCKET_ROOT] ?? tmpdir(), "steered-"));
}

/** A node at a socket that answers each line it is asked with `answer`. */
async function nodeAnswering(answer: string) {
	const socket = join(socketDir(), "node.sock");
	const asked: string[] = [];
	const listening = createServer((stream) => {
		stream.once("data", (line) => {
			asked.push(line.toString().trim());
			stream.end(`${answer}\n`);
		});
	});
	server = listening;
	await new Promise<void>((done) => listening.listen(socket, done));
	return { socket, asked };
}

describe("asking a node whether it laid a steer", () => {
	it("sends the word with where the steer lay, its name and its sha", async () => {
		const node = await nodeAnswering(
			'{"Ok":{"WasSteered":{"surface":"launcher","at":5,"typed":true}}}',
		);
		expect(await wasSteeredAt(node.socket, ASKED)).toEqual({
			kind: "vouched",
			vouch: { surface: "launcher", at: 5, typed: true },
		});
		expect(node.asked.map((line) => JSON.parse(line))).toEqual([
			{ WasSteered: ASKED },
		]);
	});

	it("reads a node that refuses the word as unknown as an older one", async () => {
		const node = await nodeAnswering(
			'{"Err":"not a request: unknown variant `WasSteered`, expected one of `Machine`"}',
		);
		expect(await wasSteeredAt(node.socket, ASKED)).toEqual({ kind: "older" });
	});

	it("says no node answered where none listens at the socket", async () => {
		const nowhere = join(socketDir(), "none.sock");
		expect(await wasSteeredAt(nowhere, ASKED, 200)).toEqual({
			kind: "unreached",
		});
	});

	it("reads a machine that names no node's socket as before the word", async () => {
		expect(await wasSteeredAt(undefined, ASKED)).toEqual({ kind: "older" });
	});
});
