/**
 * What the asks of one carry said, kept between them by the machine
 * its session left (lib/internal/carry/left-kept.ts): what is read
 * back, and what reads as nothing kept.
 */

import { mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	keepLeft,
	keptOf,
	type LeftKept,
	settledRead,
} from "../../../../lib/internal/carry/left-kept.ts";
import type { SettleLine } from "../../../../lib/internal/carry/settle.ts";
import { folder, lies, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const SESSION = "01a19111-kept";
const HYPHA = "QEST-20261218-KEPT01";
const CARRY = "2026-12-18T07:00:00.000Z";

/** A settle that let one tree go and kept another. */
const SETTLED: SettleLine[] = [
	{ kind: "tree", path: "~/trees/app-topic", did: "let go" },
	{ kind: "tree", path: "~/trees/app-other", did: "kept", why: "it changed" },
	{ kind: "failed", why: "1 of session's trees is kept" },
];

/** What both asks of the carry said. */
const KEPT: LeftKept = {
	carry: CARRY,
	landed: {
		handed: { on: "tern", arrival: { session: SESSION, whole: true } },
		shed: {
			entries: [{ path: "/scratch/snap", did: "stays", why: "a repository" }],
			taken: { file: "s.scratch.tar", bytes: 10_240, sha256: "b".repeat(64) },
		},
	},
	settled: SETTLED,
};

/** The file the session's asks are kept in under `state`. */
const fileIn = (state: string) =>
	join(state, "left", `${HYPHA}.${SESSION}.json`);

/** A state folder holding `text` as what is kept of the session. */
function holding(text: string): string {
	const state = folder(made, "state");
	mkdirSync(join(state, "left"));
	writeFileSync(fileIn(state), text);
	return state;
}

describe("what the asks of a carry said, kept by the machine left", () => {
	it("reads back what both asks said of the carry it is kept under", () => {
		const state = folder(made, "state");

		keepLeft(state, HYPHA, SESSION, KEPT);

		expect(keptOf(state, HYPHA, SESSION, CARRY)).toEqual(KEPT);
	});

	it("reads back the parts a landing took, as one sum, where the scratch went in parts", () => {
		const state = folder(made, "state");
		const taken = { parts: 3, bytes: 30_720, sha256: "c".repeat(64) };
		const inParts: LeftKept = {
			carry: CARRY,
			landed: {
				handed: { on: "tern", arrival: { session: SESSION, whole: true } },
				shed: { entries: [], taken },
			},
		};

		keepLeft(state, HYPHA, SESSION, inParts);

		expect(keptOf(state, HYPHA, SESSION, CARRY)).toEqual(inParts);
	});

	it("reads one ask's half where only that was kept", () => {
		const state = folder(made, "state");

		keepLeft(state, HYPHA, SESSION, { carry: CARRY, settled: SETTLED });

		expect(keptOf(state, HYPHA, SESSION, CARRY)).toEqual({
			carry: CARRY,
			settled: SETTLED,
		});
	});

	it("is nothing where none was kept, and for another session", () => {
		const state = folder(made, "state");
		keepLeft(state, HYPHA, SESSION, KEPT);

		expect(keptOf(folder(made, "empty"), HYPHA, SESSION, CARRY)).toBe(
			undefined,
		);
		expect(keptOf(state, HYPHA, "01a19111-other", CARRY)).toBe(undefined);
	});

	it("is nothing of a carry stamped otherwise, which a later ask writes over", () => {
		const state = folder(made, "state");
		keepLeft(state, HYPHA, SESSION, KEPT);
		const later = "2026-12-18T09:00:00.000Z";

		expect(keptOf(state, HYPHA, SESSION, later)).toBe(undefined);

		keepLeft(state, HYPHA, SESSION, { carry: later, settled: [] });
		expect(keptOf(state, HYPHA, SESSION, CARRY)).toBe(undefined);
		expect(keptOf(state, HYPHA, SESSION, later)).toEqual({
			carry: later,
			settled: [],
		});
	});

	it.each([
		["no JSON", "{"],
		["no record", "[]"],
		["a record that names no carry", JSON.stringify({ settled: SETTLED })],
	])("is nothing where the file holds %s", (_what, text) => {
		expect(keptOf(holding(text), HYPHA, SESSION, CARRY)).toBe(undefined);
	});

	it("is nothing where the file is a link", () => {
		const state = folder(made, "state");
		const elsewhere = join(folder(made, "elsewhere"), "kept.json");
		writeFileSync(elsewhere, JSON.stringify(KEPT));
		mkdirSync(join(state, "left"));
		symlinkSync(elsewhere, fileIn(state));

		expect(keptOf(state, HYPHA, SESSION, CARRY)).toBe(undefined);
	});

	it.each([
		["a line of no kind a record reads", { kind: "temp", path: "/t" }],
		[
			"a tree that became something no settle says",
			{ kind: "tree", path: "/t", did: "burned" },
		],
		["what is no line", "settled"],
	])(
		"drops a settle that holds %s, and keeps the letting-go",
		(_what, line) => {
			const state = holding(
				JSON.stringify({ ...KEPT, settled: [...SETTLED, line] }),
			);

			expect(keptOf(state, HYPHA, SESSION, CARRY)).toEqual({
				carry: CARRY,
				landed: KEPT.landed,
			});
		},
	);

	it.each([
		["an entry that names no path", { shed: { entries: [{ did: "stays" }] } }],
		["no entries", { shed: {} }],
		["no machine landed on", { handed: { arrival: {} } }],
	])(
		"drops a letting-go that holds %s, and keeps the settle",
		(_what, over) => {
			const state = holding(
				JSON.stringify({ ...KEPT, landed: { ...KEPT.landed, ...over } }),
			);

			expect(keptOf(state, HYPHA, SESSION, CARRY)).toEqual({
				carry: CARRY,
				settled: SETTLED,
			});
		},
	);

	it("keeps and reads nothing under a name that is a path", () => {
		const state = folder(made, "state");

		keepLeft(state, "../elsewhere", SESSION, KEPT);
		keepLeft(state, HYPHA, "../elsewhere", KEPT);

		expect(lies(join(state, "left"))).toBe("gone");
		expect(keptOf(state, "../elsewhere", SESSION, CARRY)).toBe(undefined);
	});
});

describe("the lines of a settle that a record reads", () => {
	it("are each tree's, a failure's and its end, in their order", () => {
		const said: SettleLine[] = [
			{ kind: "tree", path: "~/trees/app-topic", did: "let go" },
			{ kind: "lane", path: "~/lanes/one", did: "stays", why: "it is in use" },
			{ kind: "failed", why: "it stopped" },
			{ kind: "settled", session: SESSION, let: 1 },
		];

		expect(settledRead(said)).toEqual([said[0], said[2], said[3]]);
	});
});
