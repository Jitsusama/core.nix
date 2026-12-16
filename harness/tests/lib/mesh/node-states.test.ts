/**
 * Who a node holds and how each stands, asked as its list of two
 * fields, and as its sessions whole of a node that keeps no such list.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { sessionsAt } from "../../../lib/mesh/node.ts";
import { askDaemon } from "../../../lib/mesh/node-daemon.ts";
import { statesFrom } from "../../../lib/mesh/node-states.ts";
import { SOCKET_ROOT } from "../../setup/temp-root.ts";
import { charactersSearched } from "../../support/searched.ts";

let root: string;
let servers: Server[];

beforeEach(() => {
	root = mkdtempSync(join(process.env[SOCKET_ROOT] ?? tmpdir(), "ns-"));
	servers = [];
});

afterEach(async () => {
	await Promise.all(
		servers.map((server) => new Promise((done) => server.close(done))),
	);
	rmSync(root, { recursive: true, force: true });
});

/** A node at a socket here: what it was asked, and its answer to each. */
async function serving(answer: (asked: string) => string | undefined) {
	const asked: string[] = [];
	const socket = join(root, "work.sock");
	const server = createServer((client) => {
		client.setEncoding("utf8");
		client.on("data", (lines: string) => {
			for (const line of lines.split("\n").filter(Boolean)) {
				asked.push(line);
				const said = answer(line);
				if (said !== undefined) client.write(`${said}\n`);
			}
		});
	});
	servers.push(server);
	await new Promise<void>((listening) => server.listen(socket, listening));
	return { socket, asked };
}

const HELLO = JSON.stringify({ id: 1, ask: "hello" });
const LIST = JSON.stringify({
	id: 2,
	ask: "list",
	kind: "session",
	fields: ["id", "state"],
});

/** A node's list of sessions, as it says two fields of each. */
const listed = (...held: { id: string; state: string }[]) =>
	JSON.stringify({
		id: 2,
		records: held.map((one) => ({
			...one,
			key: `session:${one.id}`,
			kind: "session",
		})),
		took: 3.6,
	});

/** A node that keeps the list: hello, then what `list` says. */
const lists = (list: string) => (asked: string) =>
	asked === HELLO ? '{"id":1,"domain":"node"}' : asked === LIST ? list : "{}";

describe("asking a node who it holds and how each stands", () => {
	it("asks its list for each session's id and state alone", async () => {
		const node = await serving(
			lists(
				listed({ id: "far", state: "busy" }, { id: "gone", state: "ended" }),
			),
		);

		const held = await sessionsAt(node.socket);

		expect(node.asked).toEqual([HELLO, LIST]);
		expect(held && Object.fromEntries(held)).toEqual({
			far: "busy",
			gone: "ended",
		});
	});

	it("asks a node that keeps no such list for its sessions whole", async () => {
		const whole = JSON.stringify({
			Ok: { Sessions: [{ id: "far", state: "idle", title: "a long one" }] },
		});
		const node = await serving((asked) =>
			asked === '"Sessions"' ? whole : '{"Err":"not a request"}',
		);

		const held = await sessionsAt(node.socket);

		expect(node.asked).toEqual([HELLO, '"Sessions"']);
		expect(held && Object.fromEntries(held)).toEqual({ far: "idle" });
	});

	it("asks for its sessions whole when the list is refused", async () => {
		const whole = JSON.stringify({
			Ok: { Sessions: [{ id: "far", state: "busy" }] },
		});
		const node = await serving((asked) => {
			if (asked === HELLO) return '{"id":1,"domain":"node"}';
			if (asked === LIST) return '{"id":2,"error":"no such kind"}';
			return asked === '"Sessions"' ? whole : undefined;
		});

		const held = await sessionsAt(node.socket);

		expect(node.asked).toEqual([HELLO, LIST, '"Sessions"']);
		expect(held && Object.fromEntries(held)).toEqual({ far: "busy" });
	});

	it("takes a list of no records as nobody held, and anything else as no answer", () => {
		expect(statesFrom(listed())?.size).toBe(0);
		expect(statesFrom('{"id":2,"error":"no such kind"}')).toBeUndefined();
		expect(statesFrom("not json")).toBeUndefined();
	});

	it("passes over a record in a state it doesn't know, or with no id", () => {
		const held = statesFrom(
			JSON.stringify({
				id: 2,
				records: [
					{ id: "odd", state: "dreaming" },
					{ state: "idle" },
					{ id: "ok", state: "idle" },
				],
			}),
		);

		expect(held && Object.fromEntries(held)).toEqual({ ok: "idle" });
	});
});

describe("asking a node in its daemon interface", () => {
	it("searches a long answer that comes in many pieces once, not again at each piece", async () => {
		const answer = listed(
			...Array.from({ length: 1500 }, (_, at) => ({
				id: `session-${at}-${"x".repeat(24)}`,
				state: "idle",
			})),
		);
		const PIECE = 2000;
		const socket = join(root, "work.sock");
		const server = createServer((client) => {
			client.setEncoding("utf8");
			client.on("data", (line: string) => {
				if (line.trim() === HELLO) {
					client.write('{"id":1,"domain":"node"}\n');
					return;
				}
				const whole = `${answer}\n`;
				let from = 0;
				// Each piece once the last has gone and the loop has turned,
				// so the reader takes it a piece or two at a read.
				const next = () => {
					if (from >= whole.length || client.destroyed) return;
					client.write(whole.slice(from, from + PIECE), () =>
						setImmediate(next),
					);
					from += PIECE;
				};
				next();
			});
		});
		servers.push(server);
		await new Promise<void>((listening) => server.listen(socket, listening));

		let heard: string | undefined;
		const characters = await charactersSearched("\n", async () => {
			heard = await askDaemon(socket, { ask: "list" }, 5000);
		});

		expect(heard).toBe(answer);
		expect(
			characters,
			`the characters searched for the end of a ${answer.length} character line`,
		).toBeLessThan(answer.length * 2);
	});

	it("hears nothing from a node that answers its hello with no id", async () => {
		const node = await serving(() => '{"Err":"not a request"}');

		expect(await askDaemon(node.socket, { ask: "list" }, 1000)).toBeUndefined();
		expect(node.asked).toEqual([HELLO]);
	});
});
