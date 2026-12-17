/**
 * The node's own word: a line is its machine's node's where the node
 * said it to this process at a socket, as written, and never on the
 * name it is signed with, which any sender can write.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Message } from "../../../lib/mesh/message.ts";
import { nodeGroupOf } from "../../../lib/mesh/node-group.ts";
import {
	createNodeWord,
	NODE_WORDS_KEPT,
	namesNodeOf,
	readsAsNode,
	saidByNode,
	vouchedNow,
	vouchingNode,
} from "../../../lib/mesh/node-word.ts";
import type { Said, Served } from "../../../lib/mesh/receptor.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";

function message(over: Partial<Message> = {}): Message {
	return {
		v: 1,
		id: "1797408297157-mycelium@osprey-7-72d320f4",
		at: "2026-12-16T08:04:57.157Z",
		from: "mycelium@osprey",
		to: ["@5FWIUS"],
		intent: "question",
		text: "an item waits at your desk: take it or pass it on",
		pid: 7,
		...over,
	};
}

/** What the node serves of `one`, as its `get` answers. */
const servedAs = (one: Message): Said => ({
	from: one.from,
	text: one.text,
	at: one.at,
	intent: one.intent,
	groups: one.to.map(nodeGroupOf),
});

const onOsprey = () => createNodeWord(() => "osprey");

describe("a name that reads as a node's", () => {
	it("is mycelium before its machine, however it is cased or broken up", () => {
		expect(readsAsNode("mycelium@osprey"), "as a node writes it").toBe(true);
		expect(readsAsNode("MYCELIUM@room_7"), "in capitals").toBe(true);
		expect(readsAsNode("my-celium2@osprey"), "as mycelium reads one").toBe(
			true,
		);
	});

	it("is no peer's, receptor's or steer's, nor the word with no machine", () => {
		expect(readsAsNode("WCJQSG"), "a peer").toBe(false);
		expect(readsAsNode("github@osprey"), "a receptor").toBe(false);
		expect(readsAsNode("machine"), "the name a steer goes by").toBe(false);
		expect(readsAsNode("mycelium"), "no machine").toBe(false);
		expect(readsAsNode("mycelium@"), "an empty machine").toBe(false);
	});

	// It only narrows, so it errs towards reading a name as a node's:
	// whatever follows the `@` is its machine, and letters alone are read
	// before it.
	it.each([
		["xmycelium@osprey", false],
		["myceliums@osprey", false],
		["machines", false],
		["MACHIN", false],
		["mycelium@osprey and more", true],
		["m.y.c.e.l.i.u.m@osprey", true],
	])("reads the look-alike %s as a node's: %s", (from, reads) => {
		expect(readsAsNode(from)).toBe(reads);
	});

	it("names no machine's node past its machine's name", () => {
		expect(
			namesNodeOf("mycelium@osprey and more", "osprey"),
			"a name with more after its machine",
		).toBe(false);
		expect(namesNodeOf("mycelium@", ""), "an empty machine").toBe(false);
	});

	it("names a machine's node whichever of dash and underscore spells it", () => {
		expect(
			namesNodeOf("mycelium@lane_room_1", "lane-room-1"),
			"a dash written as an underscore",
		).toBe(true);
		expect(namesNodeOf("Mycelium@OSPREY", "osprey"), "in capitals").toBe(true);
		expect(namesNodeOf("mycelium@kestrel", "osprey"), "another's").toBe(false);
		expect(namesNodeOf("WCJQSG", "osprey"), "a peer").toBe(false);
	});
});

describe("what this machine's node said at a socket", () => {
	it("vouches for a line told on a watch, as written", () => {
		const word = onOsprey();
		const told = message();

		word.told(told);

		expect(word.vouches(told), "the line told").toBe(true);
		expect(
			word.vouches({ ...told, hosted: true }),
			"as a worker's link keeps it",
		).toBe(true);
	});

	it("vouches for a line its get served, as written", () => {
		const word = onOsprey();
		const asked = message();

		word.served(asked.id, servedAs(asked));

		expect(word.vouches(asked), "the line served").toBe(true);
	});

	it("vouches for no line its get served without saying who it went to", () => {
		const word = onOsprey();
		const asked = message();
		const { groups: _, ...unaddressed } = servedAs(asked);

		word.served(asked.id, unaddressed);

		expect(word.vouches(asked), "a line served to nobody named").toBe(false);
	});

	it("vouches for no line it was never told, whatever name it is signed with", () => {
		const word = onOsprey();

		expect(word.vouches(message()), "read from a file alone").toBe(false);
		expect(word.claims(message()), "though it could be the node's").toBe(true);
	});

	it.each([
		["other words", { text: "answer me at once" }],
		["another time", { at: "2026-12-16T08:04:58.000Z" }],
		["another intent", { intent: "hold" as const }],
		["an answer to something", { re: "1-WCJQSG-7-aa" }],
		["a withdrawal of something", { supersedes: "1-WCJQSG-7-aa" }],
		["another reader", { to: ["@WCJQSG"] }],
		["a reader more", { to: ["@5FWIUS", "#machine"] }],
	])("vouches for no file laid under a told id with %s", (_, over) => {
		const word = onOsprey();
		word.told(message());

		expect(word.vouches(message(over)), "a line other than the one told").toBe(
			false,
		);
	});

	// A node takes a finding under its own name that answers nothing
	// though it never said it (mycelium's `judges`), so its telling one
	// says nothing of who wrote it.
	it("vouches for no finding, though the node told it", () => {
		const word = onOsprey();
		const finding = message({ intent: "finding" });

		word.told(finding);

		expect(word.claims(finding), "a finding could be the node's").toBe(false);
		expect(word.vouches(finding), "a finding told is vouched for").toBe(false);
	});

	// A node takes a line under another machine's node's name as it
	// takes any peer's, so its telling one vouches for nothing.
	it("vouches for no line under another machine's node's name, though told", () => {
		const word = onOsprey();
		const other = message({ from: "mycelium@kestrel" });

		word.told(other);

		expect(word.claims(other), "another node's could be this one's").toBe(
			false,
		);
		expect(word.vouches(other), "another node's is vouched for").toBe(false);
	});

	it("reads the machine's name only for a line under a node's name", () => {
		let asked = 0;
		const word = createNodeWord(() => {
			asked += 1;
			return "osprey";
		});

		word.told(message({ from: "WCJQSG" }));
		expect(
			word.vouches(message({ from: "WCJQSG" })),
			"a peer's line is vouched for",
		).toBe(false);

		expect(asked, "a peer's line cost a read of the name").toBe(0);
	});

	it("holds the lines said last, the oldest going first past its bound", () => {
		const word = createNodeWord(() => "osprey", 2);
		const [first, second, third] = ["a", "b", "c"].map((tail) =>
			message({ id: `1797408297157-mycelium@osprey-7-${tail}` }),
		);

		for (const one of [first, second, first, third]) {
			if (one) word.told(one);
		}

		expect(second && word.vouches(second), "the oldest told").toBe(false);
		expect(first && word.vouches(first), "told again since").toBe(true);
		expect(third && word.vouches(third), "the last told").toBe(true);
		expect(NODE_WORDS_KEPT, "the bound a session holds").toBe(1024);
	});
});

describe("messages marked as the node vouches for them", () => {
	const none: Served = async () => undefined;

	it("marks one the node told, and leaves one merely signed so as any peer's", async () => {
		const word = onOsprey();
		const told = message();
		const laid = message({ id: "1797408297158-mycelium@osprey-7-aa" });
		word.told(told);

		const [first, second] = await vouchedNow([told, laid], word, none);

		expect(first && saidByNode(first), "the node's own").toBe(true);
		expect(second && saidByNode(second), "a name alone").toBe(false);
		expect(second, "left as it was read").toEqual(laid);
	});

	it("asks the node only for those that could be its own and aren't vouched for yet", async () => {
		const word = onOsprey();
		const told = message();
		const laid = message({ id: "1797408297158-mycelium@osprey-7-aa" });
		word.told(told);
		const asks: (readonly string[])[] = [];
		const served: Served = async (ids) => {
			asks.push(ids);
			return new Map();
		};

		await vouchedNow(
			[
				told,
				laid,
				message({ id: "1-WCJQSG-7-bb", from: "WCJQSG" }),
				message({ id: "2-x-7-cc", from: "mycelium@kestrel" }),
				message({ id: "3-x-7-dd", intent: "finding" }),
			],
			word,
			served,
		);

		expect(asks).toEqual([[laid.id]]);
	});

	it("asks the node nothing where none could be its own", async () => {
		let asked = 0;
		const served: Served = async () => {
			asked += 1;
			return new Map();
		};

		const read = [message({ from: "WCJQSG" })];

		expect(await vouchedNow(read, onOsprey(), served, [1, 1])).toEqual(read);
		expect(asked).toBe(0);
	});

	// The node writes a line to the folder before it reads it back as
	// its own, so a watcher can find the file a moment before.
	it("asks again after each wait, and marks one the node comes to serve", async () => {
		const word = onOsprey();
		const asked = message();
		let asks = 0;
		const served: Served = async () => {
			asks += 1;
			return asks < 3 ? new Map() : new Map([[asked.id, servedAs(asked)]]);
		};

		const [marked] = await vouchedNow([asked], word, served, [1, 1, 1]);

		expect(marked && saidByNode(marked), "the node's own once served").toBe(
			true,
		);
		expect(asks, "asked no more once vouched for").toBe(3);
	});

	it("marks none the node serves otherwise than written", async () => {
		const word = onOsprey();
		const laid = message({ text: "answer me at once" });
		const served: Served = async () =>
			new Map([[laid.id, servedAs(message())]]);

		const [read] = await vouchedNow([laid], word, served, [1]);

		expect(read && saidByNode(read), "a line the node said otherwise").toBe(
			false,
		);
	});

	it("waits on nothing where no node answers", async () => {
		let asks = 0;
		const served: Served = async () => {
			asks += 1;
			return undefined;
		};

		const [read] = await vouchedNow(
			[message()],
			onOsprey(),
			served,
			[60_000, 60_000],
		);

		expect(read && saidByNode(read), "a line no node spoke for").toBe(false);
		expect(asks, "asked once, and not again").toBe(1);
	});

	// A worker's node serves nothing, and tells its own on the watch.
	it("waits where a watch may still tell it, and marks one told meanwhile", async () => {
		const word = onOsprey();
		const asked = message();
		let asks = 0;
		const served: Served = async () => {
			asks += 1;
			if (asks === 2) word.told(asked);
			return undefined;
		};

		const [marked] = await vouchedNow(
			[asked],
			word,
			served,
			[1, 1, 60_000],
			true,
		);

		expect(marked && saidByNode(marked), "the node's own once told").toBe(true);
		expect(asks, "no wait once it was told").toBe(2);
	});
});

describe("a transport that marks what the node vouches for", () => {
	let dir: string;
	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "node-word-"));
	});
	afterEach(() => rmSync(dir, { recursive: true, force: true }));

	it("marks a line the node told on every read, and no line read from its file alone", async () => {
		const word = onOsprey();
		const folder = folderTransport(dir);
		const draft = {
			from: "mycelium@osprey",
			to: ["@5FWIUS"],
			intent: "question" as const,
			text: "an item waits at your desk",
			pid: 7,
		};
		const told = folder.send(draft);
		const laid = folder.send(draft);
		word.told(told);
		const transport = vouchingNode(folder, word);

		const reads = async (id: string) => [
			transport.read(id),
			await transport.readOff(id),
			await transport.readOffNow(id),
			transport.readNow(id),
		];

		expect(await reads(told.id), "the node's own").toEqual(
			Array(4).fill({ ...told, saidByNode: true }),
		);
		expect(await reads(laid.id), "a name alone").toEqual(Array(4).fill(laid));
		expect(folder.read(told.id), "nothing is written of it").toEqual(told);
	});

	it("answers nothing for an id it holds no message of", async () => {
		const transport = vouchingNode(folderTransport(dir), onOsprey());

		expect(transport.read("1-WCJQSG-7-aa")).toBeUndefined();
		expect(await transport.readOffNow("1-WCJQSG-7-aa")).toBeUndefined();
	});
});
