/**
 * A carried session's ask that the machine it left let go the trees
 * its carry left there: what is asked of its own node, and how each
 * thing a node may answer, or not answer, is read.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { socketName } from "../../../lib/internal/socket-name.ts";
import {
	settleAskedAt,
	settledFrom,
	settleSocket,
} from "../../../lib/mesh/settled-there.ts";
import { until } from "../../support/until.ts";
import { type MarkingNode, markingNode } from "./support/marking-node.ts";

/** A node's line saying what the machine asked settled. */
const settled = (said: Record<string, unknown>) =>
	JSON.stringify({ Ok: { Settled: said } });

describe("a node's answer to an ask to settle", () => {
	it("is each tree and scratch folder the machine asked spoke of, and how many it let go", () => {
		const line = settled({
			trees: [
				{ path: "~/trees/app-topic", did: "let go" },
				{ path: "~/trees/app-other", did: "kept", why: "2 commits since." },
			],
			scratch: [{ path: "/scratch/tmp", did: "let go", bytes: 12 }],
			let: 1,
		});

		expect(settledFrom(line)).toEqual({
			kind: "settled",
			trees: [
				{ path: "~/trees/app-topic", did: "let go" },
				{ path: "~/trees/app-other", did: "kept", why: "2 commits since." },
			],
			scratch: [{ path: "/scratch/tmp", did: "let go" }],
			let: 1,
			unread: 0,
		});
	});

	it("names no scratch folder where the machine spoke of none, and counts each row that shows no path or nothing done", () => {
		const line = settled({
			trees: [{ did: "let go" }, "a tree", { path: "\u200b", did: "kept" }],
			scratch: [{ path: "/scratch/tmp" }],
			let: 0,
		});

		expect(settledFrom(line)).toEqual({
			kind: "settled",
			trees: [],
			scratch: [],
			let: 0,
			unread: 4,
		});
	});

	it("keeps of each row only what shows, on one line, cut where another machine wrote it long", () => {
		const line = settled({
			trees: [
				{
					path: `~/trees/\u001b[8m${"a".repeat(500)}`,
					did: `kept\u200b${"!".repeat(50)}`,
					why: `2 commits since\nthe carry.${"z".repeat(300)}`,
				},
			],
			let: 0,
		});

		const read = settledFrom(line);

		const [row] = read.kind === "settled" ? read.trees : [];
		expect(row).toEqual({
			path: `~/trees/${"a".repeat(392)}...`,
			did: `kept${"!".repeat(36)}...`,
			why: `2 commits since / the carry.${"z".repeat(212)}...`,
		});
	});

	it("is a refusal in the words of whoever refused, as they show", () => {
		const line = JSON.stringify({
			Err: "kestrel keeps that carry's trees for good (kept\u001b[8m); they stay.",
		});

		expect(settledFrom(line)).toEqual({
			kind: "refused",
			why: "kestrel keeps that carry's trees for good (kept); they stay.",
		});
	});

	it.each([
		[
			"the worker socket",
			"not an ask of the worker socket: unknown variant `Settle`, expected one of `Presence`, `Send` at line 1 column 9",
		],
		[
			"its own socket",
			"not a request: unknown variant `Settle`, expected one of `Presence`, `Send` at line 1 column 9",
		],
	])(
		"is a node from before the ask where it reads no `Settle` at %s",
		(_at, Err) => {
			expect(settledFrom(JSON.stringify({ Err }))).toEqual({ kind: "before" });
		},
	);

	it("is a refusal, not this node from before, where the machine asked says those words of its own", () => {
		const Err =
			"kestrel's pi-carry refused the ask as put. It said: unknown variant `Settle`";

		expect(settledFrom(JSON.stringify({ Err }))).toEqual({
			kind: "refused",
			why: "kestrel's pi-carry refused the ask as put. It said: unknown variant 'Settle'",
		});
	});

	it("cuts a refusal past what a node hands on", () => {
		const line = JSON.stringify({ Err: `kestrel ${"no ".repeat(300)}` });

		const read = settledFrom(line);

		expect(read.kind === "refused" ? read.why.length : 0).toBe(603);
	});

	it.each([
		["no JSON", "settled, more or less"],
		["no record", "[1]"],
		["another answer", '{"Ok":"Present"}'],
		["a settling that names no trees", settled({ let: 1 })],
		["a settling that counts nothing", settled({ trees: [] })],
		["a settling that counts below nought", settled({ trees: [], let: -1 })],
	])("is unread, quoted as it shows, where it is %s", (_what, line) => {
		expect(settledFrom(line)).toEqual({ kind: "unread", text: line });
	});

	it("quotes of an answer it can't read only what shows, cut short", () => {
		const read = settledFrom(`\u001b[8mno${" answer".repeat(40)}`);

		expect(read).toEqual({
			kind: "unread",
			text: `no${" answer".repeat(40)}`.slice(0, 200).concat("..."),
		});
	});

	it("says nothing shows where an answer it can't read is empty", () => {
		expect(settledFrom("\u200b")).toEqual({
			kind: "unread",
			text: "nothing that shows",
		});
	});
});

describe("the socket a session asks its node to settle at", () => {
	/** A machine whose realm's node serves its own socket under `/run/user/7`. */
	const realm = { MYCELIUM_REALM: "work", XDG_RUNTIME_DIR: "/run/user/7" };

	it("is the worker socket where the machine names one, though its node has its own too", () => {
		const env = {
			...realm,
			MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock",
		};

		expect(settleSocket(env)).toBe("/run/mycelium/work-worker.sock");
	});

	it("is the node's own socket where the machine names no worker socket", () => {
		expect(settleSocket(realm)).toBe("/run/user/7/mycelium/work.sock");
	});

	it("is none where the machine names neither", () => {
		expect(settleSocket({})).toBeUndefined();
	});
});

describe("a node asked to settle", () => {
	let root = "";
	let node: MarkingNode | undefined;
	let hangsUp: Server | undefined;
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "settled-there-"));
	});
	afterEach(async () => {
		await node?.close();
		node = undefined;
		await new Promise((done) => (hangsUp ? hangsUp.close(done) : done(0)));
		hangsUp = undefined;
		rmSync(root, { recursive: true, force: true });
	});

	it("is asked once, as the first line of a connection, naming the machine and no session", async () => {
		node = await markingNode(join(root, "node.sock"), () =>
			settled({ trees: [], let: 0 }),
		);

		const said = await settleAskedAt(join(root, "node.sock"), {
			machine: "kestrel",
		});

		expect(said).toMatchObject({ kind: "settled", trees: [], let: 0 });
		expect(node.heard).toEqual([[{ Settle: { machine: "kestrel" } }]]);
	});

	it("names the one tree where the session names one", async () => {
		node = await markingNode(join(root, "node.sock"), () =>
			settled({ trees: [], let: 0 }),
		);

		await settleAskedAt(join(root, "node.sock"), {
			machine: "kestrel",
			tree: "/home/tern/trees/app-topic",
		});

		expect(node.heard).toEqual([
			[{ Settle: { machine: "kestrel", tree: "/home/tern/trees/app-topic" } }],
		]);
	});

	it("is silent where it takes the ask and says nothing in the time given", async () => {
		node = await markingNode(join(root, "node.sock"), () => undefined);

		const said = await settleAskedAt(
			join(root, "node.sock"),
			{ machine: "kestrel" },
			1_000,
		);

		expect(said).toEqual({ kind: "silent", hungUp: false });
		expect(node.heard).toEqual([[{ Settle: { machine: "kestrel" } }]]);
	});

	it("is silent, having hung up, where it takes the ask and ends the connection", async () => {
		const heard: string[] = [];
		hangsUp = createServer((socket) => {
			socket.on("data", (chunk) => {
				heard.push(String(chunk));
				socket.destroy();
			});
		});
		const serving = hangsUp;
		const path = join(root, "node.sock");
		await new Promise<void>((done) => serving.listen(socketName(path), done));

		const said = await settleAskedAt(path, { machine: "kestrel" });

		expect(said).toEqual({ kind: "silent", hungUp: true });
		expect(heard).toEqual(['{"Settle":{"machine":"kestrel"}}\n']);
	});

	it("is stopped, with the ask taken, where its signal ends the wait on a node that took it", async () => {
		const taken = await markingNode(join(root, "node.sock"), () => undefined);
		node = taken;
		const stopping = new AbortController();

		const asking = settleAskedAt(
			join(root, "node.sock"),
			{ machine: "kestrel" },
			undefined,
			stopping.signal,
		);
		await until("the node to take the ask", () => taken.heard[0]?.length === 1);
		stopping.abort();

		expect(await asking).toEqual({ kind: "stopped", sent: true });
	});

	it("is stopped, with nothing asked, where its signal had stopped before it began", async () => {
		node = await markingNode(join(root, "node.sock"), () =>
			settled({ trees: [], let: 0 }),
		);
		const stopping = new AbortController();
		stopping.abort();

		const said = await settleAskedAt(
			join(root, "node.sock"),
			{ machine: "kestrel" },
			undefined,
			stopping.signal,
		);

		expect(said).toEqual({ kind: "stopped", sent: false });
		expect(node.heard.flat()).toEqual([]);
	});

	it("is unreached where no node serves the socket, or the machine names none", async () => {
		const asked = { machine: "kestrel" };

		expect(await settleAskedAt(join(root, "none.sock"), asked)).toEqual({
			kind: "unreached",
		});
		expect(await settleAskedAt(undefined, asked)).toEqual({
			kind: "unreached",
		});
	});
});
