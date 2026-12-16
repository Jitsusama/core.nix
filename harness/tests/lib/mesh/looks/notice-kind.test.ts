/**
 * Which of the person's kinds of notice a look's session says it is,
 * as the look's record keeps it under `noticeKind`: `kind` on a look
 * is what it opens.
 */
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { pointAt } from "../../../../lib/mesh/looks/looks.ts";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "looks-notice-kind-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

const who = { session: "S1", address: "85PKB2", quest: "QEST-1" };
const at = new Date("2026-12-15T12:00:00Z");

/** A look to read, said in the second form, asking nothing back. */
const toRead = {
	kind: "page" as const,
	target: "https://example.test/notices",
	title: "Notices page",
	why: "",
	ask: "",
	happened: "Replies that only end on a question no longer ring.",
	matters:
		"Your bell now sounds only when a session is stuck until you answer.",
	act: "Just See",
};

/** The look's file as a reader of it finds it. */
function kept(id: string): Record<string, unknown> {
	return JSON.parse(readFileSync(join(dir, `${id}.json`), "utf8"));
}

describe("a look's kind of notice", () => {
	it("is kept as noticeKind beside what the look opens", () => {
		const look = pointAt(dir, { ...toRead, noticeKind: "important" }, who, at);

		expect(look.noticeKind).toBe("important");
		expect(kept(look.id)).toEqual(
			expect.objectContaining({ kind: "page", noticeKind: "important" }),
		);
	});

	// Unmarked writes nothing: its reader works one out by what the
	// look is, as it does for every look kept before looks said one.
	it("is left out when its session says none", () => {
		const look = pointAt(dir, toRead, who, at);

		expect(kept(look.id)).not.toHaveProperty("noticeKind");
	});

	// A look with choices waits on him, which is needs by what it is
	// and never a session's to say, so a kind said with it is dropped.
	it("is left off a look with choices, which needs the person by what it is", () => {
		const look = pointAt(
			dir,
			{
				...toRead,
				act: "Pick One",
				choices: ["Keep It", "Roll It Back"],
				follows: ["It stays as it is.", "I put the old rule back tonight."],
				noticeKind: "interest",
			},
			who,
			at,
		);

		expect(kept(look.id)).not.toHaveProperty("noticeKind");
	});

	// Pointed at again, a look is what its session says of it now.
	it("is what the newest pointing says, and nothing once that says none", () => {
		const first = pointAt(dir, { ...toRead, noticeKind: "important" }, who, at);
		const again = pointAt(dir, toRead, who, new Date(at.getTime() + 60_000));

		expect(again.id).toBe(first.id);
		expect(kept(again.id)).not.toHaveProperty("noticeKind");
	});
});
