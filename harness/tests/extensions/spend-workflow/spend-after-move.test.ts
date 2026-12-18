/**
 * Spend by role of a session moved up to building part way, from the
 * logs to the ledger: a pass finds the move its log says, wherever in
 * the log it lies, books the turns from it on to building, and reads
 * each log on from where the pass before stopped, a bounded amount a
 * pass.
 */

import {
	appendFileSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { indexSessionLogs } from "../../../extensions/spend-workflow/indexer.ts";
import { keepMoves } from "../../../extensions/spend-workflow/roles.ts";
import {
	openTurnStore,
	type TurnStore,
} from "../../../lib/core/observability/index.ts";
import { numberLedger } from "../../../lib/core/observability/ledger/index.ts";

/** The time at `minute` past nine, `second` seconds in. */
const at = (minute: number, second = 0) =>
	`2026-12-17T09:${String(minute).padStart(2, "0")}:${String(second).padStart(2, "0")}.000Z`;

/** A log's header, naming the log it continues where it continues one. */
const header = (parentSession?: string) => ({
	type: "session",
	id: "s",
	timestamp: at(0),
	cwd: "/work",
	...(parentSession === undefined ? {} : { parentSession }),
});

/** What a session was started on, or moved to. */
const changed = (provider: string, modelId: string, minute = 0) => ({
	type: "model_change",
	id: `${provider}-${modelId}`,
	timestamp: at(minute, 1),
	provider,
	modelId,
});

/** An answer that cost `dollars`, at `minute` past nine. */
const answer = (id: string, minute: number, dollars: number) => ({
	type: "message",
	id,
	timestamp: at(minute),
	message: {
		role: "assistant",
		model: "kestrel-large",
		usage: { input: 1, output: 1, cost: { total: dollars } },
		content: [],
	},
});

/** The entry a move up writes, half way through `minute` past nine. */
const movedUp = (minute: number, data: object = {}) => ({
	type: "custom",
	id: `moved-${minute}`,
	timestamp: at(minute, 30),
	customType: "moved-on-drift",
	data: {
		from: "find",
		to: "build",
		kind: "build",
		model: "osprey/kestrel-huge",
		effort: "high",
		compaction: "c1",
		...data,
	},
});

/** A person's line. */
const typed = (text: string) => ({
	type: "message",
	id: "u",
	timestamp: at(2, 10),
	message: { role: "user", content: text },
});

const asLines = (entries: readonly unknown[]) =>
	entries.map((entry) => `${JSON.stringify(entry)}\n`).join("");

/** A log started on the role `find`, with an answer at one and at two past. */
const FOUND = [
	header(),
	changed("role", "find"),
	changed("osprey", "kestrel-large"),
	answer("f1", 1, 1),
	answer("f2", 2, 2),
];

/** What follows in the log of such a session moved up at half past three. */
const MOVED = [
	changed("osprey", "kestrel-huge", 3),
	movedUp(3),
	answer("b1", 4, 4),
	answer("b2", 5, 8),
];

let dir: string;
let root: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "spend-after-move-"));
	root = join(dir, "agent", "sessions");
	mkdirSync(join(root, "work"), { recursive: true });
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** Write these entries to the end of the log `name`, as pi writes one. */
function log(name: string, entries: readonly unknown[]): string {
	const path = join(root, "work", name);
	appendFileSync(path, asLines(entries), "utf8");
	return path;
}

describe.each(["first", "numbered"] as const)(
	"a pass over the log of a session moved up, into a ledger of the %s shape",
	(shape) => {
		let store: TurnStore;

		beforeEach(async () => {
			const ledger = join(dir, "ledger.db");
			const made = await openTurnStore(ledger);
			await made.close();
			if (shape === "numbered") await numberLedger(ledger);
			store = await openTurnStore(ledger);
		});

		afterEach(async () => {
			await store.close();
		});

		const pass = () =>
			indexSessionLogs(store, join(dir, "watermarks.json"), root);

		const byRole = async () =>
			(await store.costBy("role")).map(({ key, cost, turns }) => [
				key,
				cost,
				turns,
			]);

		it("books its turns from the move on to building, and those before to the role it was started under", async () => {
			log("found.jsonl", [...FOUND, ...MOVED]);

			await pass();

			expect(await byRole(), "spend by role").toEqual([
				["build", 12, 2],
				["find", 3, 2],
			]);
			expect(await store.movesUnread(), "the logs still read").toEqual([]);
		});

		it("finds a move its log says after a pass has read the log before it", async () => {
			const path = log("found.jsonl", FOUND);
			await pass();
			expect(await byRole(), "before the move").toEqual([["find", 3, 2]]);
			expect(await store.movesUnread(), "the logs still read").toEqual([
				{ sessionId: "found.jsonl", role: "find", read: statSync(path).size },
			]);

			log("found.jsonl", MOVED);
			await pass();

			expect(await byRole(), "after it").toEqual([
				["build", 12, 2],
				["find", 3, 2],
			]);
		});

		it("books to building the turns of a log that continues a moved one's", async () => {
			log("found.jsonl", [...FOUND, ...MOVED]);
			// A rolled log: what the first log's roll keeps of it, the entry
			// of its move as it was written, and then its own answer.
			log("rolled.jsonl", [
				header(join(root, "work", "found.jsonl")),
				changed("role", "find"),
				changed("osprey", "kestrel-large"),
				...MOVED.slice(0, 2),
				answer("b2", 5, 8),
				answer("r1", 6, 16),
			]);

			await pass();

			expect(await byRole(), "spend by role").toEqual([
				["build", 28, 3],
				["find", 3, 2],
			]);
		});

		it("leaves a session started on building, or under no role, as it was", async () => {
			log("built.jsonl", [
				header(),
				changed("role", "build"),
				changed("osprey", "kestrel-huge"),
				answer("x1", 1, 1),
				movedUp(2, { to: "lead" }),
				answer("x2", 3, 2),
			]);
			log("opened.jsonl", [
				header(),
				changed("osprey", "kestrel-large"),
				answer("o1", 1, 4),
				movedUp(2),
				answer("o2", 3, 8),
			]);

			await pass();

			expect(await byRole(), "spend by role").toEqual([
				["no role", 12, 2],
				["build", 3, 2],
			]);
		});
	},
);

describe("a log read for its session's move", () => {
	/** A store that lists `unread` and keeps what a pass records. */
	function kept(unread: Awaited<ReturnType<TurnStore["movesUnread"]>>) {
		const recorded: Parameters<TurnStore["recordMoves"]>[0][number][] = [];
		const store: Pick<TurnStore, "movesUnread" | "recordMoves"> = {
			movesUnread: () => Promise.resolve(unread),
			recordMoves: (read) => {
				recorded.push(...read);
				return Promise.resolve();
			},
		};
		return { store, recorded };
	}

	/** What a pass keeps of the one log `name`, read so far to `read`. */
	async function readFrom(name: string, read = 0, passBytes?: number) {
		const { store, recorded } = kept([{ sessionId: name, role: "find", read }]);
		await keepMoves(store, [{ path: join(root, "work", name), name }], {
			...(passBytes === undefined ? {} : { bytes: passBytes }),
		});
		return recorded;
	}

	it("says the role moved to and when, and how far the log is read", async () => {
		const path = log("found.jsonl", [...FOUND, ...MOVED.slice(0, 2)]);
		const read = statSync(path).size;
		log("found.jsonl", MOVED.slice(2));

		expect(await readFrom("found.jsonl"), "what was kept").toEqual([
			{
				sessionId: "found.jsonl",
				read,
				moved: { role: "build", at: at(3, 30) },
			},
		]);
	});

	it("is read on from where the pass before stopped, and no line before it again", async () => {
		const path = log("found.jsonl", [...FOUND, ...MOVED]);
		const size = statSync(path).size;

		expect(await readFrom("found.jsonl", size), "nothing new").toEqual([]);
		log("found.jsonl", [answer("b3", 6, 1)]);
		expect(await readFrom("found.jsonl", size), "what was kept").toEqual([
			{ sessionId: "found.jsonl", read: statSync(path).size },
		]);
	});

	it("is read from its top where it is shorter than what was read of it", async () => {
		const path = log("found.jsonl", [...FOUND, ...MOVED.slice(0, 2)]);

		expect(
			await readFrom("found.jsonl", statSync(path).size + 1),
			"what was kept",
		).toMatchObject([{ moved: { role: "build" } }]);
	});

	it.each([
		["a person's line that quotes one", typed(JSON.stringify(movedUp(3)))],
		[
			"another entry that names it",
			{
				type: "custom",
				id: "x",
				timestamp: at(3),
				customType: "note",
				data: { said: "moved-on-drift" },
			},
		],
		["a move that names no role", movedUp(3, { to: 7 })],
		["a move to a word no role is shaped as", movedUp(3, { to: "Not A Role" })],
		["a move that says no time", { ...movedUp(3), timestamp: undefined }],
		["a move whose time is no time", { ...movedUp(3), timestamp: "soon" }],
	])("takes no move from %s", async (_what, entry) => {
		const path = log("found.jsonl", [...FOUND, entry]);

		expect(await readFrom("found.jsonl"), "what was kept").toEqual([
			{ sessionId: "found.jsonl", read: statSync(path).size },
		]);
	});

	it("is not read past a last line still being written", async () => {
		const path = log("found.jsonl", FOUND);
		const whole = statSync(path).size;
		appendFileSync(path, JSON.stringify(movedUp(3)));

		expect(await readFrom("found.jsonl"), "while it is written").toEqual([
			{ sessionId: "found.jsonl", read: whole },
		]);

		appendFileSync(path, "\n");
		expect(await readFrom("found.jsonl", whole), "once it ends").toMatchObject([
			{ read: statSync(path).size, moved: { role: "build" } },
		]);
	});

	it("finds a move after a line longer than one read of the file", async () => {
		log("found.jsonl", [...FOUND, typed("x".repeat(200_000)), movedUp(3)]);

		expect(await readFrom("found.jsonl"), "what was kept").toMatchObject([
			{ moved: { role: "build", at: at(3, 30) } },
		]);
	});

	it("keeps nothing for a log that is gone, or is no plain file", async () => {
		mkdirSync(join(root, "work", "folder.jsonl"));

		expect(await readFrom("gone.jsonl"), "of a log gone").toEqual([]);
		expect(await readFrom("folder.jsonl"), "of a folder").toEqual([]);
	});

	it("reads no log of a session started on building", async () => {
		log("built.jsonl", [...FOUND, movedUp(3)]);
		const { store, recorded } = kept([
			{ sessionId: "built.jsonl", role: "build", read: 0 },
		]);

		await keepMoves(store, [
			{ path: join(root, "work", "built.jsonl"), name: "built.jsonl" },
		]);

		expect(recorded, "what was kept").toEqual([]);
	});

	// A log is named for when its session began, so the names say which
	// is newest: a move made today is not read behind every old log.
	it("reads the newest logs first, where a pass has not the fill for them all", async () => {
		const names = [
			"2026-12-01T08-00-00-000Z_a.jsonl",
			"2026-12-17T08-00-00-000Z_b.jsonl",
		];
		for (const name of names) log(name, [...FOUND, movedUp(3)]);
		const { store, recorded } = kept(
			names.map((sessionId) => ({ sessionId, role: "find", read: 0 })),
		);

		await keepMoves(
			store,
			names.map((name) => ({ path: join(root, "work", name), name })),
			{ bytes: 1 },
		);

		expect(
			recorded.map(({ sessionId }) => sessionId),
			"the logs read",
		).toEqual(["2026-12-17T08-00-00-000Z_b.jsonl"]);
	});

	it("reads no log once its pass is stopped, and keeps what it had read", async () => {
		const names = ["2026-12-17T08-00-00-000Z_b.jsonl", "2026-12-01_a.jsonl"];
		for (const name of names) log(name, [...FOUND, movedUp(3)]);
		const { store, recorded } = kept(
			names.map((sessionId) => ({ sessionId, role: "find", read: 0 })),
		);
		const stopped = new AbortController();
		// The pass lets the session's work in after each log it read, which
		// is when this stop lands: after the newest log and before the next.
		setImmediate(() => stopped.abort());

		await keepMoves(
			store,
			names.map((name) => ({ path: join(root, "work", name), name })),
			{ signal: stopped.signal },
		);

		expect(
			recorded.map(({ sessionId }) => sessionId),
			"the logs whose reading was kept",
		).toEqual([names[0]]);
	});

	it("reads no log for a pass stopped before it began", async () => {
		log("found.jsonl", [...FOUND, movedUp(3)]);
		const { store, recorded } = kept([
			{ sessionId: "found.jsonl", role: "find", read: 0 },
		]);
		const stopped = new AbortController();
		stopped.abort();

		await keepMoves(
			store,
			[{ path: join(root, "work", "found.jsonl"), name: "found.jsonl" }],
			{ signal: stopped.signal },
		);

		expect(recorded, "what was kept").toEqual([]);
	});

	it("stops a pass that has read its fill at a line's end, and the next reads on", async () => {
		const names = ["two.jsonl", "one.jsonl"];
		for (const name of names) {
			// Each line longer than one read of the file.
			writeFileSync(
				join(root, "work", name),
				asLines([typed("x".repeat(100_000)), typed("y".repeat(100_000))]),
			);
		}
		const logs = names.map((name) => ({
			path: join(root, "work", name),
			name,
		}));
		const first = kept(
			names.map((sessionId) => ({ sessionId, role: "find", read: 0 })),
		);

		await keepMoves(first.store, logs, { bytes: 1 });

		const lineBytes = statSync(logs[0]?.path ?? "").size / 2;
		expect(first.recorded, "the first pass").toEqual([
			{ sessionId: "two.jsonl", read: lineBytes },
		]);

		const next = kept([
			{ sessionId: "two.jsonl", role: "find", read: lineBytes },
			{ sessionId: "one.jsonl", role: "find", read: 0 },
		]);
		await keepMoves(next.store, logs);

		expect(next.recorded, "the next pass").toEqual([
			{ sessionId: "two.jsonl", read: lineBytes * 2 },
			{ sessionId: "one.jsonl", read: lineBytes * 2 },
		]);
	});
});
