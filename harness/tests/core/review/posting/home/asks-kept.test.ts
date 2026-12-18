/**
 * The record a refused machine keeps of each ask it made of the
 * person's own machine for a review: a line an ask, with how it
 * ended and never the draft's words, so the asks of one review can
 * be counted and a draft refused for a reason is known again.
 */

import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	asksKept,
	draftDigest,
	type HomeAsk,
} from "../../../../../lib/core/review/posting/home/asks-kept.ts";

const PAGE = "https://github.com/harbour/quay/pull/7";
const HEAD = "0123456789abcdef0123456789abcdef01234567";
const DRAFT = draftDigest('{"body":"Reads well."}');

const ASK: HomeAsk = {
	page: PAGE,
	head: HEAD,
	draft: DRAFT,
	ask: 1,
	code: 255,
	ended: "node",
};

/** A record file in a folder of its own, not yet made. */
function file(): string {
	return join(mkdtempSync(join(tmpdir(), "asks-kept-")), "review", "a.jsonl");
}

describe("the record of asks made of the person's own machine", () => {
	it("keeps each ask as one line, with when, by which session and how it ended", () => {
		const at = file();
		const kept = asksKept(at, "01a1", () => Date.UTC(2026, 0, 2, 3, 4, 5));

		kept.wrote(ASK);
		kept.wrote({ ...ASK, ask: 2, code: 0, ended: "posted" });

		const lines = readFileSync(at, "utf8").trimEnd().split("\n");
		expect(lines.map((line) => JSON.parse(line))).toEqual([
			{ at: "2026-01-02T03:04:05.000Z", session: "01a1", ...ASK },
			{
				at: "2026-01-02T03:04:05.000Z",
				session: "01a1",
				...ASK,
				ask: 2,
				code: 0,
				ended: "posted",
			},
		]);
	});

	it("names a draft by a digest that holds none of its words", () => {
		expect(DRAFT).toMatch(/^[0-9a-f]{64}$/);
		expect(draftDigest('{"body":"Reads well!"}')).not.toBe(DRAFT);
	});

	it("says how each ask of a draft on a pull ended, and of no other draft or pull", () => {
		const kept = asksKept(file(), undefined);
		kept.wrote({ ...ASK, ended: "busy" });
		kept.wrote(ASK);
		kept.wrote({ ...ASK, page: `${PAGE}0`, ended: "held" });
		kept.wrote({ ...ASK, draft: draftDigest("another"), ended: "gate" });

		expect(kept.ended(PAGE, DRAFT)).toEqual(["busy", "node"]);
	});

	it("says nothing ended where no record was written yet", () => {
		expect(asksKept(file(), undefined).ended(PAGE, DRAFT)).toEqual([]);
	});

	it("reads past a line cut short, and one that is no ask", () => {
		const at = file();
		const kept = asksKept(at, undefined);
		kept.wrote(ASK);
		writeFileSync(at, `${readFileSync(at, "utf8")}[1]\n{"page":"${PAGE}`);

		expect(kept.ended(PAGE, DRAFT)).toEqual(["node"]);
	});

	it("lets an ask go where its line can't be written", () => {
		const at = file();
		mkdirSync(at, { recursive: true });
		const kept = asksKept(at, undefined);

		expect(() => kept.wrote(ASK)).not.toThrow();
		expect(kept.ended(PAGE, DRAFT)).toEqual([]);
	});
});
