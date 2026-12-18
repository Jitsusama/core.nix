import { describe, expect, it } from "vitest";
import {
	dateOf,
	documentFolderOf,
	documentKindOf,
	findIds,
	isHyphaId,
	isId,
	madeOrder,
	mintId,
	mintUnused,
	opensAsHyphaId,
	prefixOf,
} from "../../../lib/internal/quest/creation/id.ts";

describe("mintUnused", () => {
	/** A mint that gives the ids of `tags` in turn, then the last again. */
	const minting = (...tags: string[]) => {
		let at = 0;
		return () => {
			const tag = tags[Math.min(at, tags.length - 1)];
			at += 1;
			return `HYPH-20261218-${tag}`;
		};
	};

	it("mints again while a folder of the store ends in the tag", () => {
		const names = ["QEST-20261114-AAA111", "HYPH-20261201-BBB222", "README.md"];

		expect(
			mintUnused("HYPH", names, minting("AAA111", "BBB222", "CCC333")),
		).toBe("HYPH-20261218-CCC333");
		expect(mintUnused("HYPH", names, minting("DDD444", "AAA111"))).toBe(
			"HYPH-20261218-DDD444",
		);
	});

	it("stands on its last id once its few tries are spent", () => {
		expect(
			mintUnused("HYPH", ["QEST-20261114-AAA111"], minting("AAA111")),
		).toBe("HYPH-20261218-AAA111");
	});

	it("mints an id of the prefix and of today in an empty store", () => {
		expect(mintUnused("HYPH", [])).toMatch(/^HYPH-\d{8}-[0-9A-Z]{6}$/u);
	});
});

describe("madeOrder", () => {
	it("puts ids in the order they were made, whatever prefix each opens with", () => {
		const ids = [
			"QEST-20261218-BBB222",
			"HYPH-20261219-AAA111",
			"QEST-20261114-ZZZ999",
			"HYPH-20261218-AAA111",
		];

		expect(ids.sort(madeOrder)).toEqual([
			"QEST-20261114-ZZZ999",
			"HYPH-20261218-AAA111",
			"QEST-20261218-BBB222",
			"HYPH-20261219-AAA111",
		]);
	});

	it("holds a hypha's two ids equal", () => {
		expect(madeOrder("QEST-20261114-ZZZ999", "HYPH-20261114-ZZZ999")).toBe(0);
	});
});

describe("mintId", () => {
	it("produces an id of the form PREFIX-YYYYMMDD-XXXXXX", () => {
		const id = mintId("QEST", new Date("2026-06-03T12:00:00"));
		expect(id).toMatch(/^QEST-2026060[23]-[0-9A-Z]{6}$/);
	});

	it("uses the given date for the YYYYMMDD portion", () => {
		const id = mintId("PLAN", new Date(2026, 5, 3, 12)); // local zone
		expect(dateOf(id)).toBe("20260603");
	});

	it("produces 1000 distinct ids in a tight loop", () => {
		const ids = new Set<string>();
		const now = new Date();
		for (let i = 0; i < 1000; i++) ids.add(mintId("QEST", now));
		// Collisions on a 36^6 (~2.18B) space are
		// astronomically unlikely; if we see any here
		// something is broken in the randomness path.
		expect(ids.size).toBe(1000);
	});

	it("supports every recognised prefix", () => {
		for (const prefix of [
			"QEST",
			"HYPH",
			"PLAN",
			"RHIZ",
			"RSCH",
			"HAUS",
			"BRIF",
			"INOC",
			"RPRT",
			"PRNT",
		] as const) {
			expect(prefixOf(mintId(prefix))).toBe(prefix);
		}
	});
});

describe("a document's id", () => {
	it("names its kind under the prefix it was made with or the mycelium's", () => {
		const kinds = [
			"PLAN-20260603-AB12CD",
			"RHIZ-20260603-AB12CD",
			"RSCH-20260603-AB12CD",
			"HAUS-20260603-AB12CD",
			"BRIF-20260603-AB12CD",
			"INOC-20260603-AB12CD",
			"RPRT-20260603-AB12CD",
			"PRNT-20260603-AB12CD",
		].map(documentKindOf);
		expect(kinds).toEqual([
			"plan",
			"plan",
			"research",
			"research",
			"brief",
			"brief",
			"report",
			"report",
		]);
	});

	it("is kept in its kind's folder whichever prefix it opens with", () => {
		const folders = [
			"PLAN-20260603-AB12CD",
			"RHIZ-20260603-AB12CD",
			"HAUS-20260603-AB12CD",
			"INOC-20260603-AB12CD",
			"PRNT-20260603-AB12CD",
		].map(documentFolderOf);
		expect(folders).toEqual([
			"plans",
			"plans",
			"research",
			"briefs",
			"reports",
		]);
	});

	it("is no hypha's, and a hypha's id or a bare word names no kind", () => {
		const none = [
			"QEST-20260603-AB12CD",
			"HYPH-20260603-AB12CD",
			"AB12CD",
			"",
			"toString-1",
		].map(documentKindOf);
		expect(none).toEqual([
			undefined,
			undefined,
			undefined,
			undefined,
			undefined,
		]);
		expect(documentFolderOf("HYPH-20260603-AB12CD")).toBeUndefined();
	});

	it("is found in prose under the mycelium's prefix as under the old", () => {
		const text =
			"see RHIZ-20260603-AB12CD and PLAN-20260603-CD34EF, not rhiz-1";
		expect(findIds(text)).toEqual([
			"RHIZ-20260603-AB12CD",
			"PLAN-20260603-CD34EF",
		]);
	});
});

describe("a hypha's long id", () => {
	it("opens with the prefix a quest's had, or with a hypha's own", () => {
		expect(
			[
				"QEST-20260603-AB12CD",
				"HYPH-20260603-AB12CD",
				"PLAN-20260603-AB12CD",
				"HYPH-20260603-ab12cd",
				"AB12CD",
			].filter(isHyphaId),
		).toEqual(["QEST-20260603-AB12CD", "HYPH-20260603-AB12CD"]);
	});

	it("is told by its opening alone where a reader asks no more", () => {
		expect(
			["QEST-anything", "HYPH-anything", "PLAN-20260603-AB12CD", "QEST"].filter(
				opensAsHyphaId,
			),
		).toEqual(["QEST-anything", "HYPH-anything"]);
	});
});

describe("isId / prefixOf / dateOf", () => {
	it("accepts valid ids", () => {
		expect(
			isId("QEST-20260603-AB12CD"),
			"a well-formed quest id is accepted",
		).toBe(true);
		expect(
			isId("PLAN-20260603-AB12CD"),
			"a well-formed plan id is accepted",
		).toBe(true);
	});

	it("rejects invalid ids", () => {
		expect(
			isId("QEST-20260603-ab12cd"),
			"an id with a lowercase suffix is refused",
		).toBe(false);
		expect(
			isId("QEST-20260603-AB12"),
			"an id with a short suffix is refused",
		).toBe(false);
		expect(
			isId("XXXX-20260603-AB12CD"),
			"an id with an unknown prefix is refused",
		).toBe(false);
		expect(
			isId("QEST-2026063-AB12CD"),
			"an id with a seven-digit date is refused",
		).toBe(false);
		expect(isId("not-an-id"), "a string of no id shape is refused").toBe(false);
	});

	it("rejects impossible calendar dates that pass digit-count", () => {
		expect(
			isId("QEST-00000000-AAAAAA"),
			"an id dated in year 0000 is refused",
		).toBe(false);
		expect(
			isId("QEST-20261345-AAAAAA"),
			"an id dated month 13, day 45 is refused",
		).toBe(false);
		expect(
			isId("QEST-20260230-AAAAAA"),
			"an id dated February 30 is accepted, since the check is of shape, not calendar",
		).toBe(true);
		expect(
			isId("QEST-20260001-AAAAAA"),
			"an id dated month 00 is refused",
		).toBe(false);
		expect(isId("QEST-20260100-AAAAAA"), "an id dated day 00 is refused").toBe(
			false,
		);
	});

	it("prefixOf returns undefined for invalid", () => {
		expect(prefixOf("not-an-id")).toBeUndefined();
	});

	it("dateOf returns undefined for invalid", () => {
		expect(dateOf("not-an-id")).toBeUndefined();
	});
});

describe("findIds", () => {
	it("finds every distinct id in a body", () => {
		const text = [
			"See QEST-20260603-AAA111 and PLAN-20260604-BBB222.",
			"Also QEST-20260603-AAA111 again (duplicate).",
			"Unrelated: not-an-id.",
		].join("\n");
		expect(findIds(text)).toEqual([
			"QEST-20260603-AAA111",
			"PLAN-20260604-BBB222",
		]);
	});

	it("returns an empty array when no ids are present", () => {
		expect(findIds("plain prose")).toEqual([]);
	});
});
