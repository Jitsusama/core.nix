/**
 * Spend by the role a session was started under, from the logs to the
 * tool's answer: a pass keeps the role each log's head says on the
 * session's row, in either shape a ledger stands in, a turn a continued
 * log holds too is counted once, and the tool says spend by role with
 * each model that answered under it. The head is read from disk a
 * piece at a time and no further than a bound, whatever the log holds.
 */

import { appendFileSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { indexSessionLogs } from "../../../extensions/spend-workflow/indexer.ts";
import {
	HEAD_BYTES,
	keepRoles,
} from "../../../extensions/spend-workflow/roles.ts";
import { openDb } from "../../../lib/core/internal/sqlite/db.ts";
import {
	openTurnStore,
	type TurnStore,
} from "../../../lib/core/observability/index.ts";
import { numberLedger } from "../../../lib/core/observability/ledger/index.ts";
import { loadedSpendTool } from "./loaded-tool.ts";

/** A log's header, naming the log it continues where it continues one. */
const header = (parentSession?: string) => ({
	type: "session",
	id: "s",
	timestamp: "2026-12-17T09:00:00.000Z",
	cwd: "/work",
	...(parentSession === undefined ? {} : { parentSession }),
});

/** What a session was started on, or moved to: a role is a model of the provider `role`. */
const changed = (provider: string, modelId: string) => ({
	type: "model_change",
	id: `${provider}-${modelId}`,
	timestamp: "2026-12-17T09:00:01.000Z",
	provider,
	modelId,
});

/** An answer that cost `dollars`, at `minute` past nine. */
const answer = (id: string, minute: number, dollars: number) => ({
	type: "message",
	id,
	timestamp: `2026-12-17T09:${String(minute).padStart(2, "0")}:00.000Z`,
	message: {
		role: "assistant",
		model: "kestrel-large",
		usage: { input: 1, output: 1, cost: { total: dollars } },
		content: [],
	},
});

const asLines = (entries: readonly unknown[]) =>
	entries.map((entry) => `${JSON.stringify(entry)}\n`).join("");

/** A log started on the role `find` and moved to the model it runs on. */
const FOUND = [
	header(),
	changed("role", "find"),
	changed("osprey", "kestrel-large"),
	answer("f1", 1, 1),
	answer("f2", 2, 2),
];

/**
 * A log of a session handed the kind of work `list` in its seed: it
 * opens on what its machine starts any session on, is moved, and says
 * the role in the entry its move writes.
 */
const HANDED = [
	header(),
	changed("osprey", "kestrel-small"),
	changed("osprey", "kestrel-large"),
	{
		type: "custom",
		id: "kept",
		customType: "started-on-role",
		data: { role: "list", kind: "list", rank: 0 },
	},
	answer("h1", 4, 16),
];

/** A log a person opened on a model by name. */
const OPENED = [
	header(),
	changed("osprey", "kestrel-large"),
	answer("o1", 3, 4),
];

let dir: string;
let root: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "spend-by-role-"));
	root = join(dir, "agent", "sessions");
	mkdirSync(join(root, "work"), { recursive: true });
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** Write these entries to the end of the log `name` in the store of logs, as pi writes one. */
function log(name: string, entries: readonly unknown[]): string {
	const path = join(root, "work", name);
	appendFileSync(path, asLines(entries), "utf8");
	return path;
}

describe.each(["first", "numbered"] as const)(
	"a pass over the logs, into a ledger of the %s shape",
	(shape) => {
		let ledger: string;
		let store: TurnStore;

		beforeEach(async () => {
			ledger = join(dir, "ledger.db");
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

		it("keeps the role each log's head says, and says no role for a session started on a model", async () => {
			log("found.jsonl", FOUND);
			log("opened.jsonl", OPENED);

			await pass();

			expect(await byRole()).toEqual([
				["no role", 4, 1],
				["find", 3, 2],
			]);
			expect(await store.rolesUnread()).toEqual([]);
		});

		it("keeps the role the entry of its start says, for a session handed a kind of work that named no model", async () => {
			log("handed.jsonl", HANDED);
			log("opened.jsonl", OPENED);

			await pass();

			expect(await byRole()).toEqual([
				["list", 16, 1],
				["no role", 4, 1],
			]);
			expect(await store.rolesUnread()).toEqual([]);
		});

		it("counts once, under its history's role, what a log that continues another holds of it", async () => {
			log("found.jsonl", FOUND);
			// A rolled log or a fork: the first log's entries as they stood,
			// then its own, started on another role since.
			log("continued.jsonl", [
				header(join(root, "work", "found.jsonl")),
				...FOUND.slice(1),
				changed("role", "build"),
				answer("c1", 5, 8),
			]);

			await pass();

			expect(await byRole()).toEqual([["find", 11, 3]]);
			expect((await store.total()).cost).toBe(11);
		});

		it("reads the role of a log a pass before had read whole and kept no role for", async () => {
			log("found.jsonl", FOUND);
			await pass();
			// As a pass of a harness from before roles leaves the row: the
			// log read to its end, and no word of a role.
			const raw = await openDb(ledger);
			await raw.exec("UPDATE sessions SET role = NULL");
			await raw.close();

			const again = await pass();

			expect(again).toMatchObject({ scanned: 0, skipped: 1 });
			expect(await byRole()).toEqual([["find", 3, 2]]);
		});

		it("reads a log again for its role until its head says one", async () => {
			log("started.jsonl", [header()]);
			await pass();
			expect(await store.rolesUnread()).toEqual(["started.jsonl"]);

			log("started.jsonl", [changed("role", "watch"), answer("w1", 1, 1)]);
			await pass();

			expect(await byRole()).toEqual([["watch", 1, 1]]);
			expect(await store.rolesUnread()).toEqual([]);
		});

		it("fails where the ledger can't take the roles, what the logs gave standing, and reads them on the next", async () => {
			log("found.jsonl", FOUND);
			const busy: TurnStore = Object.create(store, {
				recordRoles: {
					value: () => Promise.reject(new Error("the ledger is busy")),
				},
			});

			await expect(
				indexSessionLogs(busy, join(dir, "watermarks.json"), root),
			).rejects.toThrow("the ledger is busy");

			expect(await byRole()).toEqual([["no role", 3, 2]]);
			await pass();
			expect(await byRole()).toEqual([["find", 3, 2]]);
		});
	},
);

describe("the head of a log, read for its role", () => {
	/** The role kept for the one log `name`, where the ledger holds no word of it. */
	async function keptFor(name: string): Promise<string | null | undefined> {
		let kept: ReadonlyMap<string, string | null> = new Map();
		await keepRoles(
			{
				rolesUnread: () => Promise.resolve([name]),
				recordRoles: (started) => {
					kept = started;
					return Promise.resolve();
				},
			},
			[{ path: join(root, "work", name), name }],
		);
		return kept.get(name);
	}

	/** A person's line of about `bytes`, which says nothing of a role. */
	const typed = (bytes: number) => ({
		type: "message",
		id: "u",
		message: { role: "user", content: "x".repeat(bytes) },
	});

	it("is read past a line longer than one read of the file", async () => {
		log("long.jsonl", [header(), typed(10_000), changed("role", "find")]);

		expect(await keptFor("long.jsonl")).toBe("find");
	});

	it("is not read from a last line still being written", async () => {
		const path = log("writing.jsonl", [header()]);
		appendFileSync(path, JSON.stringify(changed("role", "find")));

		expect(await keptFor("writing.jsonl")).toBeUndefined();

		appendFileSync(path, "\n");
		expect(await keptFor("writing.jsonl")).toBe("find");
	});

	it("says no role of a log that has not said by the end of its head, and reads no further", async () => {
		log("late.jsonl", [header(), typed(HEAD_BYTES), changed("role", "find")]);

		expect(await keptFor("late.jsonl")).toBeNull();
	});

	it("keeps nothing for a log that is gone, or is no plain file", async () => {
		mkdirSync(join(root, "work", "folder.jsonl"));

		expect(await keptFor("gone.jsonl")).toBeUndefined();
		expect(await keptFor("folder.jsonl")).toBeUndefined();
	});
});

describe("the spend tool, asked by role", () => {
	const { tool: spend, answer: answered } = loadedSpendTool(() => dir);

	it("offers role among what it groups by, and says what a role is", () => {
		const tool = spend();

		expect(JSON.stringify(tool.parameters)).toContain('"role"');
		expect(tool.description).toContain("thinking level or role");
		expect(tool.description).toContain(
			"a session started on a model by name is under no role",
		);
	});

	it("says what each role cost, and each role with each model that answered under it", async () => {
		log("found.jsonl", FOUND);
		log("opened.jsonl", OPENED);

		const said = await answered({ by: "role" });

		expect(said).toMatch(/Cost by role \(2\)\n {2}no role +\$4\.00 +1 turns/);
		expect(said).toMatch(/\n {2}find +\$3\.00 +2 turns/);
		expect(said).toMatch(
			/Cost by role and model \(2\)\n {2}no role on kestrel-large +\$4\.00/,
		);
		expect(said).toMatch(/\n {2}find on kestrel-large +\$3\.00 +2 turns/);
	});
});
