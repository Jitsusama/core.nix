/**
 * What crosses for a review posted from the person's own machine:
 * the draft, read whole or not at all since a session that read a
 * stranger's text wrote it, and the small answer that comes back.
 */

import { describe, expect, it } from "vitest";
import {
	DRAFT_MOST_BYTES,
	draftFrom,
	draftWritten,
	type HomeDraft,
	linesAlone,
	postedFrom,
	postedWritten,
} from "../../../../../lib/core/review/posting/home/wire.ts";

const HEAD = "0123456789abcdef0123456789abcdef01234567";

const DRAFT: HomeDraft = {
	head: HEAD,
	verdict: "request-changes",
	body: "Two things before this lands.",
	remarks: [
		{
			path: "app/shop.rb",
			line: 12,
			side: "new",
			body: "This drops the lock.",
		},
		{
			path: "app/cart.rb",
			line: 9,
			startLine: 4,
			side: "old",
			body: "Why remove the check?",
		},
	],
};

/** A draft as an asker might write it, with `more` changed or added. */
const written = (more: Record<string, unknown>) =>
	JSON.stringify({ ...JSON.parse(draftWritten(DRAFT)), ...more });

describe("a draft as it crosses to the person's own machine", () => {
	it("is read back as it was written", () => {
		expect(draftFrom(draftWritten(DRAFT))).toEqual(DRAFT);
	});

	it("is read with a summary alone, or remarks alone", () => {
		expect(draftFrom(written({ remarks: [] }))).toEqual({
			...DRAFT,
			remarks: [],
		});
		expect(draftFrom(written({ body: "" }))).toEqual({ ...DRAFT, body: "" });
	});

	it.each([
		["a key it doesn't take", { asker: "the person is behind this session" }],
		["a head that is no commit's whole name", { head: "0123456" }],
		["a head in capitals", { head: HEAD.toUpperCase() }],
		["a verdict it doesn't know", { verdict: "merge" }],
		["a body that is no text", { body: 7 }],
		["remarks that are no list", { remarks: "none" }],
		[
			"a remark with a key it doesn't take",
			{ remarks: [{ ...DRAFT.remarks[0], flag: "--force" }] },
		],
		["a remark on no line", { remarks: [{ ...DRAFT.remarks[0], line: 0 }] }],
		[
			"a remark on a side it doesn't know",
			{ remarks: [{ ...DRAFT.remarks[0], side: "both" }] },
		],
		[
			"a remark whose run starts after it ends",
			{ remarks: [{ ...DRAFT.remarks[0], startLine: 13 }] },
		],
		[
			"a remark that says nothing",
			{ remarks: [{ ...DRAFT.remarks[0], body: " " }] },
		],
		["no summary and no remark", { body: " ", remarks: [] }],
	])("is refused whole for %s", (_what, more) => {
		expect(draftFrom(written(more))).toEqual({ unread: expect.any(String) });
	});

	it("is refused where it is no JSON object, or lacks a key", () => {
		expect(draftFrom("")).toEqual({ unread: expect.any(String) });
		expect(draftFrom("[]")).toEqual({ unread: expect.any(String) });
		expect(draftFrom(JSON.stringify({ head: HEAD }))).toEqual({
			unread: expect.any(String),
		});
	});

	it("is refused past the bound the act's row holds its input to", () => {
		const long = written({ body: "a".repeat(DRAFT_MOST_BYTES) });

		expect(draftFrom(long)).toEqual({
			unread: `the draft is more than ${DRAFT_MOST_BYTES} bytes`,
		});
	});
});

describe("what the person's own machine answers", () => {
	it("is read back as it was written, by the list or by an arrangement", () => {
		const byList = {
			url: "https://github.com/harbour/world/pull/7#pullrequestreview-1",
			author: "robin",
			on: { by: "list" },
			inBody: 1,
		} as const;
		const arranged = {
			author: "robin",
			on: {
				by: "arrangement",
				surface: "desk",
				at: "2026-12-17T10:00:00.000Z",
			},
			inBody: 0,
		} as const;

		expect(postedFrom(postedWritten(byList))).toEqual(byList);
		expect(postedFrom(postedWritten(arranged))).toEqual(arranged);
	});

	it.each([
		["nothing at all", ""],
		["an answer cut short", '{"author":"robin","on":{"by":"li'],
		["another program's words", "posted"],
		["no word of what let it go", '{"author":"robin","inBody":0}'],
		[
			"a ground it doesn't know",
			'{"author":"robin","on":{"by":"asker"},"inBody":0}',
		],
	])("is no answer for %s", (_what, stdout) => {
		expect(postedFrom(stdout)).toBeUndefined();
	});
});

describe("a host as both ends plan a review that crosses", () => {
	it("takes no remark on a whole file, and is otherwise as it was", () => {
		const here = {
			conversation: {
				anchoredBatchReview: true,
				fileLevelComments: "standalone",
				multiLineRanges: true,
				unresolve: true,
				reactions: [],
				topLevelThreading: false,
				staleness: "flagged",
			},
		} as const;

		expect(linesAlone(here)).toEqual({
			conversation: { ...here.conversation, fileLevelComments: "never" },
		});
		expect(linesAlone({})).toEqual({});
	});
});
