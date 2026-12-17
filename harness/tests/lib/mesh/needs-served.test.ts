import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { keepNeedOnce, type NeedRecord } from "../../../lib/mesh/need-route.ts";
import { keepNeedStart } from "../../../lib/mesh/need-start.ts";
import {
	MOST_NEEDS_SERVED,
	NEEDS_SERVED_FILE,
	NEEDS_SERVED_FOR_MS,
	serveNeed,
	serveNeedStart,
} from "../../../lib/mesh/needs-served.ts";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "needs-served-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

const NOW = Date.parse("2026-12-16T14:00:00Z");

/** A need asked `ms` ago by KESTR1, found at `fit` or lost. */
function need(
	tail: string,
	fit: string | null,
	more: Partial<NeedRecord> = {},
	ms = 60_000,
): NeedRecord {
	return {
		need: `KESTR1/${tail}`,
		asker: "KESTR1",
		words: ["gate", "queue"],
		at: NOW - ms,
		path: fit === null ? [] : [fit],
		fit,
		cells: 40,
		...more,
	};
}

/** What the file the node serves holds. */
function served(): { v: number; needs: Record<string, unknown>[] } {
	return JSON.parse(readFileSync(join(dir, NEEDS_SERVED_FILE), "utf8"));
}

describe("the needs a node serves", () => {
	it("keeps a need found as one record, its words counted and never said", async () => {
		await serveNeed(dir, need("a.1", "OSPRE2"), "kestrel", NOW);

		expect(served()).toEqual({
			v: 1,
			needs: [
				{
					need: "KESTR1/a.1",
					asker: "KESTR1",
					at: "2026-12-16T13:59:00.000Z",
					machine: "kestrel",
					fit: "OSPRE2",
					cells: 40,
					words: 2,
				},
			],
		});
	});

	it("says why a need went to no cell", async () => {
		await serveNeed(dir, need("b.1", null), "kestrel", NOW);
		await serveNeed(
			dir,
			need("b.2", null, { ended: ["SKIFF3"] }),
			"kestrel",
			NOW,
		);
		await serveNeed(
			dir,
			need("b.3", null, { stopped: ["TERN44"] }),
			"kestrel",
			NOW,
		);
		await serveNeed(
			dir,
			need("b.4", null, { unlisted: true, door: "worker" }),
			"kestrel",
			NOW,
		);

		const why = Object.fromEntries(
			served().needs.map((one) => [one.need, one.why]),
		);
		expect(why).toEqual({
			"KESTR1/b.1": "none",
			"KESTR1/b.2": "ended",
			"KESTR1/b.3": "stopped",
			"KESTR1/b.4": "unlisted",
		});
	});

	it("keeps a need sent on as the one record, with who turned it away", async () => {
		await serveNeed(dir, need("c.1", "OSPRE2"), "kestrel", NOW);
		await serveNeed(
			dir,
			need("c.1", "SKIFF3", { notMine: ["OSPRE2"], named: true }, 30_000),
			"kestrel",
			NOW,
		);

		const { needs } = served();
		expect(needs).toHaveLength(1);
		expect(needs[0]).toMatchObject({
			need: "KESTR1/c.1",
			// When it was asked, not when it was sent on.
			at: "2026-12-16T13:59:00.000Z",
			fit: "SKIFF3",
			not_mine: ["OSPRE2"],
			named: true,
		});
	});

	it("names the cell a need started on its record", async () => {
		await serveNeed(dir, need("d.1", null), "kestrel", NOW);
		await serveNeedStart(
			dir,
			"KESTR1/d.1",
			{ machine: "osprey", held: "0a1b2c3d" },
			NOW,
		);

		expect(served().needs[0]).toMatchObject({
			need: "KESTR1/d.1",
			fit: null,
			started: { machine: "osprey", held: "0a1b2c3d" },
		});
	});

	it("keeps a start said of a need it holds no record of nowhere", async () => {
		await serveNeedStart(
			dir,
			"KESTR1/e.1",
			{ machine: "osprey", held: "0a1b2c3d" },
			NOW,
		);

		expect(served().needs).toEqual([]);
	});

	it("lets go of a need older than it serves, newest first", async () => {
		await serveNeed(
			dir,
			need("f.old", "OSPRE2", {}, NEEDS_SERVED_FOR_MS + 1),
			"kestrel",
			NOW,
		);
		await serveNeed(dir, need("f.1", "OSPRE2", {}, 120_000), "kestrel", NOW);
		await serveNeed(dir, need("f.2", "OSPRE2", {}, 60_000), "kestrel", NOW);

		expect(served().needs.map((one) => one.need)).toEqual([
			"KESTR1/f.2",
			"KESTR1/f.1",
		]);
	});

	it("serves no more than its most, the oldest let go", async () => {
		const needs = Array.from({ length: MOST_NEEDS_SERVED }, (_, n) => ({
			need: `KESTR1/g.${n}`,
			asker: "KESTR1",
			at: new Date(NOW - 60_000 - n).toISOString(),
			machine: "kestrel",
			fit: "OSPRE2",
			cells: 40,
			words: 1,
		}));
		writeFileSync(
			join(dir, NEEDS_SERVED_FILE),
			JSON.stringify({ v: 1, needs }),
		);

		await serveNeed(dir, need("g.new", "OSPRE2", {}, 1_000), "kestrel", NOW);

		const now = served().needs;
		expect(now).toHaveLength(MOST_NEEDS_SERVED);
		expect(now[0]?.need).toBe("KESTR1/g.new");
		expect(now.at(-1)?.need).toBe(`KESTR1/g.${MOST_NEEDS_SERVED - 2}`);
	});

	it("is kept with the day's line of a need, and of the cell it started", async () => {
		// Kept by the clock, as a session keeps one, so asked a minute ago.
		const lost = need("i.1", null, { at: Date.now() - 60_000 });

		await keepNeedOnce(dir, lost);
		await keepNeedStart(dir, {
			need: lost.need,
			asker: lost.asker,
			key: "0f0f",
			at: lost.at,
			asking: true,
		});
		await keepNeedStart(dir, {
			need: lost.need,
			asker: lost.asker,
			key: "0f0f",
			at: lost.at,
			started: { machine: "tern", held: "9e8d7c6b" },
		});

		expect(served().needs).toHaveLength(1);
		expect(served().needs[0]).toMatchObject({
			need: "KESTR1/i.1",
			fit: null,
			why: "none",
			started: { machine: "tern", held: "9e8d7c6b" },
		});
	});

	it("keeps the same ask sent again within minutes as the one need", async () => {
		const asked = Date.now() - 120_000;
		await keepNeedOnce(dir, need("j.1", "OSPRE2", { at: asked }));
		await keepNeedOnce(dir, need("j.2", "OSPRE2", { at: asked + 60_000 }));

		expect(served().needs.map((one) => one.need)).toEqual(["KESTR1/j.1"]);
	});

	it("starts again from a file it can't read", async () => {
		writeFileSync(join(dir, NEEDS_SERVED_FILE), "{ torn");

		await serveNeed(dir, need("h.1", "OSPRE2"), "kestrel", NOW);

		expect(served().needs.map((one) => one.need)).toEqual(["KESTR1/h.1"]);
	});
});
